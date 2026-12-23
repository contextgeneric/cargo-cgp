//! Detecting a mistake in a body that `#[handle_error]` or `#[handle_log]` rewrites
//! (`[CGP-E080]` to `[CGP-E083]`).
//!
//! Each detector reads the signal's facts and leaves the choice of the code to the rustc-free
//! [`body_mistake`].
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/body-mistakes.md`.

use cargo_cgp_error_processing::{
    BodyMistakeFacts, BodyMistakeKind, BodySignal, LogFieldForm, LogFieldNotLogValue,
    QuestionMarkOnForeignError, UntypedRaise, WrapForeignError, body_mistake,
};
use cargo_cgp_item_names::{
    CGP_ERROR_CRATE, CGP_LOG_EXTRA_CRATE, LOG_KEYS_CONST, LOG_VALUE_BINDING_PREFIX, LOG_VALUE_TRAIT,
};
use rustc_ast::LitKind;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{self as hir, Expr, ExprKind, GenericArg, MatchSource, Node, QPath};
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_infer::traits::Obligation;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _, TypingMode, Upcast as _};
use rustc_span::def_id::DefId;
use rustc_span::{Span, sym};
use rustc_trait_selection::traits::ObligationCause;
use rustc_trait_selection::traits::query::evaluate_obligation::InferCtxtExt as _;

use crate::resolve::label::render_ty;
use crate::resolve::query::{
    ExprTyper, enclosing_trait_impl, holds, is_cgp_definition_impl, is_cgp_item, local_body_exprs,
};

/// The trait whose `Error` is the context's abstract error type.
const HAS_ERROR_TYPE_TRAIT: &str = "HasErrorType";

/// The raise traits whose bound declares a source type for `.raise_error()`.
const RAISE_TRAITS: [&str; 2] = ["CanRaiseErrorWithContext", "CanRaiseError"];

/// The wrap traits whose call `.wrap_error()` lowers to.
const WRAP_TRAITS: [&str; 2] = ["CanWrapErrorWithContext", "CanWrapError"];

/// Recognize the `E0277` of a `?` on a foreign error in a host's body, with its caret on the `?` at
/// `primary_span`, and recover the error that the `?` cannot convert. `None` for any other
/// diagnostic.
///
/// Postcondition: `Some` only when all of these hold:
/// - a `?` desugaring ends at `primary_span`, in a method of an impl that `#[cgp_fn]`,
///   `#[cgp_impl]`, or `#[cgp_module]` lowered, outside a closure;
/// - the method returns a `Result` whose error is the projection `HasErrorType::Error` of
///   `cgp-error` on a type parameter, the impl's context;
/// - the typer reads the `?`'s operand as a `Result` whose error type holds no inference variable.
///
/// The model's `declared` says whether a clause of the impl bounds a type by one of `cgp-error`'s
/// raise traits over that error type.
pub fn detect_question_mark_on_foreign_error(
    tcx: TyCtxt<'_>,
    primary_span: Span,
) -> Option<QuestionMarkOnForeignError> {
    let (try_expr, operand) = local_body_exprs(tcx).find_map(|expr| match expr.kind {
        ExprKind::Match(scrutinee, _, MatchSource::TryDesugar(_))
            if expr.span.hi() == primary_span.hi() && expr.span.contains(primary_span) =>
        {
            match scrutinee.kind {
                ExprKind::Call(_, [operand]) => Some((expr, operand)),
                _ => None,
            }
        }
        _ => None,
    })?;
    let owner = tcx.hir_enclosing_body_owner(try_expr.hir_id).to_def_id();
    let impl_did = enclosing_trait_impl(tcx, owner)?;
    let source = result_error_type(tcx, operand);
    let facts = BodyMistakeFacts {
        signal: BodySignal::QuestionMarkConversion,
        in_host_body: is_cgp_definition_impl(tcx, impl_did),
        // A `?` in a closure returns from the closure. Only typeck gives a closure's signature, so
        // the tool cannot confirm its error type there.
        confirmed: !tcx.is_closure_like(owner)
            && returns_abstract_error(tcx, owner)
            && source.is_some(),
    };
    match (body_mistake(facts)?, source) {
        (BodyMistakeKind::QuestionMarkOnForeignError, Some(source)) => {
            Some(QuestionMarkOnForeignError {
                source: render_ty(tcx, source),
                declared: declares_raise_of(tcx, impl_did, source),
            })
        }
        _ => None,
    }
}

/// Recognize the `E0277` of an untyped `.raise_error()` in a host's body, with its caret on the
/// magic method at `primary_span`, and recover the function and the receiver's error type. `None`
/// for any other diagnostic.
///
/// Postcondition: `Some` only when all of these hold:
/// - a call overlapping `primary_span` calls an associated function of `cgp-error`'s
///   `CanRaiseErrorWithContext` or `CanRaiseError` through a qualified path whose trait segment
///   writes its source type as `_`, the call `#[handle_error]` writes for an untyped
///   `.raise_error()`;
/// - the call sits in a method of an impl that `#[cgp_fn]`, `#[cgp_impl]`, or `#[cgp_module]`
///   lowered.
///
/// The model's `function` is the function that holds the call, through any closure, since its
/// attribute lists the sources. Its `source` is the error type of the magic method's lowered
/// `match`, when the typer reads it.
pub fn detect_untyped_raise(tcx: TyCtxt<'_>, primary_span: Span) -> Option<UntypedRaise> {
    let (call, method, impl_did) = magic_call_at(tcx, primary_span, |callee| {
        is_untyped_raise_path(tcx, callee)
    })?;
    let facts = BodyMistakeFacts {
        signal: BodySignal::UntypedRaise,
        in_host_body: is_cgp_definition_impl(tcx, impl_did),
        confirmed: true,
    };
    let BodyMistakeKind::UntypedRaise = body_mistake(facts)? else {
        return None;
    };
    Some(UntypedRaise {
        function: tcx.item_name(tcx.typeck_root_def_id(method)).to_string(),
        source: lowered_match_source(tcx, call, method).map(|source| render_ty(tcx, source)),
    })
}

/// Recognize the `E0308` of `.wrap_error()` on a `Result` whose error is not the context's, in a
/// host's body, with its caret on the magic method at `primary_span`, and recover that error type.
/// `None` for any other diagnostic.
///
/// Postcondition: `Some` only when all of these hold:
/// - a call overlapping `primary_span` calls an associated function of `cgp-error`'s
///   `CanWrapErrorWithContext` or `CanWrapError` through a qualified path, the call
///   `#[handle_error]` writes for `.wrap_error()`;
/// - the call sits in a method of an impl that `#[cgp_fn]`, `#[cgp_impl]`, or `#[cgp_module]`
///   lowered;
/// - the typer reads the error type of the `match` the magic method lowers to, and it is not the
///   context's abstract `Error`.
pub fn detect_wrap_foreign_error(tcx: TyCtxt<'_>, primary_span: Span) -> Option<WrapForeignError> {
    let (call, method, impl_did) =
        magic_call_at(tcx, primary_span, |callee| is_wrap_path(tcx, callee))?;
    let source = lowered_match_source(tcx, call, method);
    let facts = BodyMistakeFacts {
        signal: BodySignal::WrapErrorMismatch,
        in_host_body: is_cgp_definition_impl(tcx, impl_did),
        // `.wrap_error()` takes a `Result` already holding the abstract `Error`, so an `E0308` at
        // its call is another mismatch.
        confirmed: source.is_some_and(|source| !is_abstract_error(tcx, source)),
    };
    match (body_mistake(facts)?, source) {
        (BodyMistakeKind::WrapForeignError, Some(source)) => Some(WrapForeignError {
            source: render_ty(tcx, source),
        }),
        _ => None,
    }
}

/// Recognize the `E0277` of a `#[handle_log]` macro's field whose type is not a `LogValue`, in a
/// host's body, with its caret on the macro's call at `primary_span`, and recover the field, its
/// type, and the form that decides the fix. `None` for any other diagnostic.
///
/// Postcondition: `Some` only when all of these hold:
/// - the macro's expansion at `primary_span` casts the binding `__cgp_log_value_N` of exactly one
///   field to `&dyn LogValue`, `cgp-log-extra`'s trait, whose value's type, references peeled, does
///   not implement `LogValue` in the impl's environment;
/// - the call sits in a method of an impl that `#[cgp_fn]`, `#[cgp_impl]`, or `#[cgp_module]`
///   lowered;
/// - the expansion's `__CGP_LOG_KEYS` const holds a key at position `N`.
///
/// The form is generic for a type parameter, abstract for a projection on a type parameter, whose
/// trait the fix bounds, and concrete otherwise, with the formatting traits the solver confirms.
/// A call inside a closure takes its name from the function that holds the closure.
pub fn detect_log_field_not_log_value(
    tcx: TyCtxt<'_>,
    primary_span: Span,
) -> Option<LogFieldNotLogValue> {
    let callsite = primary_span.source_callsite();
    // The macro spans the items it generates on its call's `!`, so they share the caret's call
    // site.
    let from_call = |span: Span| span.source_callsite() == callsite;
    let mut failing = local_body_exprs(tcx)
        .filter(|expr| from_call(expr.span))
        .filter_map(|expr| log_value_cast(tcx, expr))
        .filter_map(|(position, value, method, log_value)| {
            let ty = field_value_ty(tcx, method, value)?.peel_refs();
            (!implements(tcx, method, log_value, ty)).then_some((position, ty, method))
        });
    let (position, ty, method) = failing.next()?;
    if failing.next().is_some() {
        return None;
    }
    let impl_did = enclosing_trait_impl(tcx, method)?;
    let field = log_key_at(tcx, &from_call, position)?;
    let function = tcx.typeck_root_def_id(method);
    let facts = BodyMistakeFacts {
        signal: BodySignal::LogValueBound,
        in_host_body: is_cgp_definition_impl(tcx, impl_did),
        confirmed: true,
    };
    let BodyMistakeKind::LogFieldNotLogValue = body_mistake(facts)? else {
        return None;
    };
    let function = tcx.item_name(function).to_string();
    let (ty_name, form) = match ty.kind() {
        ty::Param(param) => (param.name.to_string(), LogFieldForm::Generic { function }),
        ty::Alias(_, alias) => {
            let ty::AliasTyKind::Projection { def_id } = alias.kind else {
                return None;
            };
            if !matches!(alias.self_ty().kind(), ty::Param(_)) {
                return None;
            }
            let trait_name = tcx.item_name(tcx.parent(def_id)).to_string();
            (
                tcx.item_name(def_id).to_string(),
                LogFieldForm::Abstract {
                    function,
                    trait_name,
                },
            )
        }
        _ => (
            render_ty(tcx, ty),
            LogFieldForm::Concrete {
                debug: implements_diagnostic_trait(tcx, sym::Debug, ty),
                display: implements_diagnostic_trait(tcx, sym::Display, ty),
            },
        ),
    };
    Some(LogFieldNotLogValue {
        field,
        ty: ty_name,
        form,
    })
}

/// The position, the value, the method, and `LogValue`'s `DefId` of a `#[handle_log]` expansion's
/// cast `__cgp_log_value_N as &dyn LogValue`, or `None` for any other expression. The value is the
/// expression the binding takes a reference to, the field's own expression.
fn log_value_cast<'tcx>(
    tcx: TyCtxt<'tcx>,
    expr: &'tcx Expr<'tcx>,
) -> Option<(usize, &'tcx Expr<'tcx>, DefId, DefId)> {
    let ExprKind::Cast(binding, target) = expr.kind else {
        return None;
    };
    let hir::TyKind::Ref(_, object, _) = target.kind else {
        return None;
    };
    let hir::TyKind::TraitObject(bounds, _) = object.kind else {
        return None;
    };
    let trait_did = bounds.first()?.trait_ref.trait_def_id()?;
    if !is_cgp_item(tcx, trait_did, LOG_VALUE_TRAIT, CGP_LOG_EXTRA_CRATE) {
        return None;
    }
    let ExprKind::Path(QPath::Resolved(None, path)) = binding.kind else {
        return None;
    };
    let Res::Local(binding_id) = path.res else {
        return None;
    };
    let name = tcx.hir_name(binding_id);
    let position = name
        .as_str()
        .strip_prefix(LOG_VALUE_BINDING_PREFIX)?
        .parse()
        .ok()?;
    let Node::LetStmt(local) = tcx.parent_hir_node(binding_id) else {
        return None;
    };
    let ExprKind::AddrOf(_, _, value) = local.init?.kind else {
        return None;
    };
    let method = tcx.hir_enclosing_body_owner(expr.hir_id).to_def_id();
    Some((position, value, method, trait_did))
}

/// The type of a log field's value. A parameter of the function `method` takes its declared input,
/// which keeps an abstract type that `#[use_type]` writes. Any other expression, a closure's
/// parameter included, takes the type the typer reads.
fn field_value_ty<'tcx>(tcx: TyCtxt<'tcx>, method: DefId, value: &Expr<'tcx>) -> Option<Ty<'tcx>> {
    if let ExprKind::Path(QPath::Resolved(None, path)) = value.kind
        && let Res::Local(binding_id) = path.res
        && !tcx.is_closure_like(method)
        && let Some(local) = method.as_local()
        && let Some(index) = tcx
            .hir_body_owned_by(local)
            .params
            .iter()
            .position(|param| param.pat.hir_id == binding_id)
    {
        let input = tcx
            .fn_sig(method)
            .instantiate_identity()
            .skip_norm_wip()
            .inputs()
            .skip_binder()
            .get(index)
            .copied()?;
        return Some(tcx.erase_and_anonymize_regions(input));
    }
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let typer = ExprTyper::new(&infcx);
    let ty = typer.resolve(typer.ty(value)?);
    (!ty.has_non_region_infer()).then(|| tcx.erase_and_anonymize_regions(ty))
}

/// Whether `ty` implements the trait `trait_did` in the environment of `method`.
fn implements<'tcx>(tcx: TyCtxt<'tcx>, method: DefId, trait_did: DefId, ty: Ty<'tcx>) -> bool {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let obligation = Obligation::new(
        tcx,
        ObligationCause::dummy(),
        tcx.param_env(method),
        ty::TraitRef::new(tcx, trait_did, [ty]),
    );
    infcx.predicate_must_hold_modulo_regions(&obligation)
}

/// Whether `ty` implements the standard trait that the diagnostic item `name` names, such as
/// `Debug` or `Display`.
fn implements_diagnostic_trait<'tcx>(
    tcx: TyCtxt<'tcx>,
    name: rustc_span::Symbol,
    ty: Ty<'tcx>,
) -> bool {
    tcx.get_diagnostic_item(name).is_some_and(|did| {
        holds(
            tcx,
            ty::Binder::dummy(ty::TraitRef::new(tcx, did, [ty])).upcast(tcx),
        )
    })
}

/// The key at `position` of the `__CGP_LOG_KEYS` const in the expansion that `from_call` accepts.
fn log_key_at(
    tcx: TyCtxt<'_>,
    from_call: &impl Fn(Span) -> bool,
    position: usize,
) -> Option<String> {
    local_body_exprs(tcx)
        .filter(|expr| from_call(expr.span))
        .filter(|expr| {
            // A closure has no name, so `opt_item_name` reads every body owner.
            tcx.opt_item_name(tcx.hir_enclosing_body_owner(expr.hir_id).to_def_id())
                .is_some_and(|name| name.as_str() == LOG_KEYS_CONST)
        })
        .find_map(|expr| {
            let ExprKind::AddrOf(_, _, array) = expr.kind else {
                return None;
            };
            let ExprKind::Array(keys) = array.kind else {
                return None;
            };
            match keys.get(position)?.kind {
                ExprKind::Lit(lit) => match lit.node {
                    LitKind::Str(key, _) => Some(key.to_string()),
                    _ => None,
                },
                _ => None,
            }
        })
}

/// The innermost call overlapping `primary_span` whose callee `is_magic` accepts, with the method
/// whose body holds it and that method's trait impl.
fn magic_call_at<'tcx>(
    tcx: TyCtxt<'tcx>,
    primary_span: Span,
    is_magic: impl Fn(&Expr<'tcx>) -> bool,
) -> Option<(&'tcx Expr<'tcx>, DefId, DefId)> {
    let mut calls: Vec<&Expr<'tcx>> = local_body_exprs(tcx)
        .filter(|expr| expr.span.overlaps(primary_span))
        .filter(|expr| matches!(expr.kind, ExprKind::Call(callee, _) if is_magic(callee)))
        .collect();
    calls.sort_by_key(|expr| expr.span.hi() - expr.span.lo());
    let call = calls.into_iter().next()?;
    let method = tcx.hir_enclosing_body_owner(call.hir_id).to_def_id();
    let impl_did = enclosing_trait_impl(tcx, method)?;
    Some((call, method, impl_did))
}

/// The error type of the `match` that a magic method's call lowers to, when the typer reads it.
/// The `match`'s scrutinee is the method's receiver. The macro spans its `match` on the magic
/// method's `.`, so the `match` overlaps the call, in the same body, rather than containing it.
fn lowered_match_source<'tcx>(
    tcx: TyCtxt<'tcx>,
    call: &Expr<'tcx>,
    method: DefId,
) -> Option<Ty<'tcx>> {
    let matched = local_body_exprs(tcx).find(|expr| {
        matches!(expr.kind, ExprKind::Match(_, _, MatchSource::Normal))
            && expr.span.overlaps(call.span)
            && tcx.hir_enclosing_body_owner(expr.hir_id).to_def_id() == method
    })?;
    match matched.kind {
        ExprKind::Match(scrutinee, _, _) => result_error_type(tcx, scrutinee),
        _ => None,
    }
}

/// Whether `callee` is a qualified path to an associated function of one of `cgp-error`'s wrap
/// traits.
fn is_wrap_path(tcx: TyCtxt<'_>, callee: &Expr<'_>) -> bool {
    let ExprKind::Path(QPath::Resolved(Some(_), path)) = callee.kind else {
        return false;
    };
    let Res::Def(DefKind::AssocFn, fn_did) = path.res else {
        return false;
    };
    WRAP_TRAITS
        .iter()
        .any(|name| is_cgp_item(tcx, tcx.parent(fn_did), name, CGP_ERROR_CRATE))
}

/// Whether `callee` is a qualified path to an associated function of one of `cgp-error`'s raise
/// traits whose trait segment writes the source type as `_`.
fn is_untyped_raise_path(tcx: TyCtxt<'_>, callee: &Expr<'_>) -> bool {
    let ExprKind::Path(QPath::Resolved(Some(_), path)) = callee.kind else {
        return false;
    };
    let Res::Def(DefKind::AssocFn, fn_did) = path.res else {
        return false;
    };
    let trait_did = tcx.parent(fn_did);
    let untyped = path
        .segments
        .iter()
        .rev()
        .nth(1)
        .and_then(|segment| segment.args)
        .is_some_and(|args| matches!(args.args, [GenericArg::Infer(_)]));
    untyped
        && RAISE_TRAITS
            .iter()
            .any(|name| is_cgp_item(tcx, trait_did, name, CGP_ERROR_CRATE))
}

/// The error type of `expr`'s `Result`, as the typer reads it. `None` when the typer does not read
/// `expr` as a `Result`, or leaves part of its error type unknown.
fn result_error_type<'tcx>(tcx: TyCtxt<'tcx>, expr: &Expr<'tcx>) -> Option<Ty<'tcx>> {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let typer = ExprTyper::new(&infcx);
    let ty = typer.resolve(typer.ty(expr)?);
    let ty::Adt(adt, args) = ty.kind() else {
        return None;
    };
    if !tcx.is_diagnostic_item(sym::Result, adt.did()) {
        return None;
    }
    let error = args.type_at(1);
    (!error.has_non_region_infer()).then(|| tcx.erase_and_anonymize_regions(error))
}

/// Whether `method` returns a `Result` whose error is `cgp-error`'s `HasErrorType::Error` on a type
/// parameter, as a host's body that imports the context's `Error` does.
fn returns_abstract_error(tcx: TyCtxt<'_>, method: DefId) -> bool {
    let output = tcx
        .fn_sig(method)
        .instantiate_identity()
        .skip_norm_wip()
        .output()
        .skip_binder();
    let ty::Adt(adt, args) = output.kind() else {
        return false;
    };
    if !tcx.is_diagnostic_item(sym::Result, adt.did()) {
        return false;
    }
    is_abstract_error(tcx, args.type_at(1))
}

/// Whether `ty` is `cgp-error`'s `HasErrorType::Error` on a type parameter, the context's abstract
/// error inside a host's body.
fn is_abstract_error(tcx: TyCtxt<'_>, ty: Ty<'_>) -> bool {
    let ty::Alias(_, alias) = ty.kind() else {
        return false;
    };
    let ty::AliasTyKind::Projection { def_id } = alias.kind else {
        return false;
    };
    is_cgp_item(
        tcx,
        tcx.parent(def_id),
        HAS_ERROR_TYPE_TRAIT,
        CGP_ERROR_CRATE,
    ) && matches!(alias.self_ty().kind(), ty::Param(_))
}

/// Whether a clause of `impl_did` bounds a type by one of `cgp-error`'s raise traits over `source`,
/// so an untyped `.raise_error()` on that error resolves.
fn declares_raise_of<'tcx>(tcx: TyCtxt<'tcx>, impl_did: DefId, source: Ty<'tcx>) -> bool {
    tcx.clauses_of(impl_did)
        .clauses
        .iter()
        .filter_map(|(clause, _)| clause.as_trait_clause())
        .map(|clause| clause.skip_binder().trait_ref)
        .any(|trait_ref| {
            RAISE_TRAITS
                .iter()
                .any(|name| is_cgp_item(tcx, trait_ref.def_id, name, CGP_ERROR_CRATE))
                && trait_ref
                    .args
                    .types()
                    .nth(1)
                    .is_some_and(|arg| tcx.erase_and_anonymize_regions(arg) == source)
        })
}
