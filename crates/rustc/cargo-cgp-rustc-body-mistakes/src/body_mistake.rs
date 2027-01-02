//! Reading from the compiler what the decisions on a mistake in a body that `#[handle_error]` or
//! `#[handle_log]` rewrites ask.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/body-mistakes.md`.

use cargo_cgp_body_mistakes::{
    BodySite, ErrorCall, ErrorCallKind, ErrorCallLister, ErrorCallListerComponent,
    ErrorTraitRecognizer, ErrorTraitRecognizerComponent, FormattingChecker,
    FormattingCheckerComponent, HasBodySiteType, HasErrorBodyTypes, HasLogCallTypes,
    HasWrittenAliasType, LogCall, LogCallLister, LogCallListerComponent, LogField, LogValueChecker,
    LogValueCheckerComponent, MatchedErrorReader, MatchedErrorReaderComponent, QuestionMark,
    QuestionMarkLister, QuestionMarkListerComponent, RaisedSourceLister,
    RaisedSourceListerComponent, ReturnedErrorReader, ReturnedErrorReaderComponent, WrittenAlias,
    WrittenAliasReader, WrittenAliasReaderComponent,
};
use cargo_cgp_facts::{HasCallType, HasDefIdType, HasSpanType, HasTyType};
use cargo_cgp_item_names::{
    CAN_RAISE_ERROR_TRAIT, CAN_RAISE_ERROR_WITH_CONTEXT_TRAIT, CGP_ERROR_CRATE,
    CGP_IMPL_CONTEXT_ARGUMENT, CGP_LOG_EXTRA_CRATE, HAS_ERROR_TYPE_TRAIT, INNER_MODULE_ENDING,
    LOG_KEYS_CONST, LOG_VALUE_TRAIT, RAISE_TRAITS, WRAP_TRAITS,
};
use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_exprs::{ExprTyper, local_binding};
use cargo_cgp_rustc_handle::{HasTcx, RustcFactTypes, find_cgp_trait, is_cgp_item};
use cargo_cgp_rustc_impls::enclosing_trait_impl;
use cargo_cgp_rustc_solver::{holds, holds_under, normalized_under};
use cgp::prelude::*;
use rustc_ast::LitKind;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{
    self as hir, CoroutineDesugaring, CoroutineKind, CoroutineSource, Expr, ExprKind, GenericArg,
    HirId, MatchSource, Node, PatKind, QPath, UnOp,
};
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _, TypingMode, Upcast as _};
use rustc_span::def_id::DefId;
use rustc_span::{Span, Symbol, kw, sym};

use crate::bound_name::param_name_ty;

/// What is around the expression `expr`: the function, through any closure, and the trait impl that
/// it is an item of.
fn body_site<'tcx>(tcx: TyCtxt<'tcx>, expr: HirId) -> BodySite<RustcFactTypes<'tcx>> {
    let owner = tcx.hir_enclosing_body_owner(expr).to_def_id();
    let function = tcx.typeck_root_def_id(owner);
    BodySite::<RustcFactTypes<'tcx>> {
        function,
        impl_did: enclosing_trait_impl(tcx, function)
            .filter(|&impl_did| tcx.opt_parent(function) == Some(impl_did)),
        in_closure: tcx.is_closure_like(owner) && !is_body_of_async_fn(tcx, owner),
        takes_context: takes_context(tcx, function),
    }
}

/// Whether the first parameter of `function` is a receiver, or the context that `#[cgp_impl]`
/// writes in place of one.
fn takes_context(tcx: TyCtxt<'_>, function: DefId) -> bool {
    // A constant has no parameters to read.
    tcx.def_kind(function).is_fn_like()
        && matches!(
            tcx.fn_arg_idents(function).first(),
            Some(Some(first))
                if first.name == kw::SelfLower || first.as_str() == CGP_IMPL_CONTEXT_ARGUMENT
        )
}

/// Whether `owner` is the coroutine that the compiler makes of the body of an `async` function.
fn is_body_of_async_fn(tcx: TyCtxt<'_>, owner: DefId) -> bool {
    matches!(
        tcx.coroutine_kind(owner),
        Some(CoroutineKind::Desugared(
            CoroutineDesugaring::Async,
            CoroutineSource::Fn
        ))
    )
}

/// Finds the `match` that the compiler lowers each `?` to.
#[cgp_impl(new ReadTryDesugarings)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasSpanType.{Span = Span},
    HasTyType.{Ty = Ty<'tcx>},
    HasCallType.{Call = HirId},
    HasBodySiteType.{open BodySite},
    HasErrorBodyTypes.{open QuestionMark},
)]
impl<'tcx> QuestionMarkLister {
    fn question_marks_at(&self, caret: Span) -> Vec<QuestionMark> {
        let tcx = self.tcx();
        local_body_exprs(tcx)
            .filter_map(|expr| match expr.kind {
                ExprKind::Match(scrutinee, _, MatchSource::TryDesugar(_))
                    if expr.span.hi() == caret.hi() && expr.span.contains(caret) =>
                {
                    match scrutinee.kind {
                        ExprKind::Call(_, [operand]) => Some(QuestionMark {
                            site: body_site(tcx, expr.hir_id),
                            error: result_error_type(tcx, operand),
                        }),
                        _ => None,
                    }
                }
                _ => None,
            })
            .collect()
    }
}

/// Finds the calls by the trait that their path names.
#[cgp_impl(new ReadQualifiedCalls)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasSpanType.{Span = Span},
    HasTyType.{Ty = Ty<'tcx>},
    HasCallType.{Call = HirId},
    HasBodySiteType.{open BodySite},
    HasErrorBodyTypes.{open ErrorCall},
)]
impl<'tcx> ErrorCallLister {
    fn error_calls_at(&self, caret: Span) -> Vec<ErrorCall> {
        let tcx = self.tcx();
        local_body_exprs(tcx)
            .filter(|expr| expr.span.overlaps(caret))
            .filter_map(|expr| {
                Some(ErrorCall {
                    call: expr.hir_id,
                    site: body_site(tcx, expr.hir_id),
                    kind: error_call_kind(tcx, expr)?,
                    length: (expr.span.hi() - expr.span.lo()).0,
                })
            })
            .collect()
    }
}

/// Which call `call` is, when it goes by a qualified path to a function of one of `cgp-error`'s
/// traits. `None` for any other expression, and for a raise whose source type the path names.
fn error_call_kind(tcx: TyCtxt<'_>, call: &Expr<'_>) -> Option<ErrorCallKind> {
    let ExprKind::Call(callee, _) = call.kind else {
        return None;
    };
    let trait_did = error_trait_of_call(tcx, callee)?;
    if is_wrap_trait(tcx, trait_did) {
        return Some(ErrorCallKind::Wrap);
    }
    let ExprKind::Path(QPath::Resolved(_, path)) = callee.kind else {
        return None;
    };
    let untyped = path
        .segments
        .iter()
        .rev()
        .nth(1)
        .and_then(|segment| segment.args)
        .is_some_and(|args| matches!(args.args, [GenericArg::Infer(_)]));
    let is_wrapped = matches!(
        tcx.parent_hir_node(call.hir_id),
        Node::Expr(outer) if error_call_kind(tcx, outer) == Some(ErrorCallKind::Wrap)
    );
    untyped.then_some(if is_wrapped {
        ErrorCallKind::UntypedRaiseAndWrap
    } else {
        ErrorCallKind::UntypedRaise
    })
}

/// The one of `cgp-error`'s traits that `callee`, a qualified path, names a function of.
fn error_trait_of_call(tcx: TyCtxt<'_>, callee: &Expr<'_>) -> Option<DefId> {
    let ExprKind::Path(QPath::Resolved(Some(_), path)) = callee.kind else {
        return None;
    };
    let Res::Def(DefKind::AssocFn, fn_did) = path.res else {
        return None;
    };
    let trait_did = tcx.parent(fn_did);
    (is_wrap_trait(tcx, trait_did) || is_raise_trait(tcx, trait_did)).then_some(trait_did)
}

/// Whether `trait_did` is one of `cgp-error`'s traits that wrap an error.
fn is_wrap_trait(tcx: TyCtxt<'_>, trait_did: DefId) -> bool {
    WRAP_TRAITS
        .iter()
        .any(|name| is_cgp_item(tcx, trait_did, name, CGP_ERROR_CRATE))
}

/// Whether `trait_did` is one of `cgp-error`'s traits that raise an error.
fn is_raise_trait(tcx: TyCtxt<'_>, trait_did: DefId) -> bool {
    RAISE_TRAITS
        .iter()
        .any(|name| is_cgp_item(tcx, trait_did, name, CGP_ERROR_CRATE))
}

/// Finds the `match` by the name that the call takes the error by, which a pattern of it binds.
#[cgp_impl(new ReadMatchOfError)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasCallType.{Call = HirId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> MatchedErrorReader {
    fn matched_error(&self, call: Call) -> Option<Ty> {
        let tcx = self.tcx();
        let error = local_binding(handled_error(tcx, tcx.hir_expect_expr(call))?)?;
        result_error_type(tcx, scrutinee_of_err(tcx, error)?)
    }
}

/// The argument of `call` that holds the error, when it is a call of one of `cgp-error`'s traits. A
/// function of the traits with a context takes the context before the error, and one that wraps
/// takes the detail after it.
fn handled_error<'tcx>(tcx: TyCtxt<'tcx>, call: &Expr<'tcx>) -> Option<&'tcx Expr<'tcx>> {
    let ExprKind::Call(callee, args) = call.kind else {
        return None;
    };
    let trait_did = error_trait_of_call(tcx, callee)?;
    let after = usize::from(is_wrap_trait(tcx, trait_did));
    args.iter().rev().nth(after)
}

/// The value of the `match` whose arm for an `Err` binds the whole error as `binding`.
fn scrutinee_of_err<'tcx>(tcx: TyCtxt<'tcx>, binding: HirId) -> Option<&'tcx Expr<'tcx>> {
    let Node::Pat(pat) = tcx.parent_hir_node(binding) else {
        return None;
    };
    let PatKind::TupleStruct(QPath::Resolved(None, path), [_], _) = pat.kind else {
        return None;
    };
    let Res::Def(DefKind::Ctor(..), ctor_did) = path.res else {
        return None;
    };
    if tcx.lang_items().result_err_variant() != Some(tcx.parent(ctor_did)) {
        return None;
    }
    let Node::Arm(arm) = tcx.parent_hir_node(pat.hir_id) else {
        return None;
    };
    match tcx.parent_hir_node(arm.hir_id) {
        Node::Expr(Expr {
            kind: ExprKind::Match(scrutinee, _, MatchSource::Normal),
            ..
        }) => Some(scrutinee),
        _ => None,
    }
}

/// The error type of `expr`'s `Result`, as the typer reads it. `None` when the typer does not read
/// `expr` as a `Result`, or leaves part of its error type unknown.
fn result_error_type<'tcx>(tcx: TyCtxt<'tcx>, expr: &Expr<'tcx>) -> Option<Ty<'tcx>> {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let typer = ExprTyper::new(&infcx);
    let error = error_of_result(tcx, typer.resolve(typer.ty(expr)?))?;
    (!error.has_non_region_infer()).then(|| tcx.erase_and_anonymize_regions(error))
}

/// The error type of `ty` when it is the standard `Result`.
fn error_of_result<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
    let ty::Adt(adt, args) = ty.kind() else {
        return None;
    };
    tcx.is_diagnostic_item(sym::Result, adt.did())
        .then(|| args.type_at(1))
}

/// Reads the return type off the signature.
#[cgp_impl(new ReadSignatureOutput)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> ReturnedErrorReader {
    fn returned_error(&self, function: DefId) -> Option<Ty> {
        let tcx = self.tcx();
        // A constant has no signature to read.
        if !tcx.def_kind(function).is_fn_like() {
            return None;
        }
        let sig = tcx.fn_sig(function).instantiate_identity().skip_norm_wip();
        let output = tcx.instantiate_bound_regions_with_erased(sig).output();
        let returned = if tcx.asyncness(function).is_async() {
            tcx.get_impl_future_output_ty(output)?
        } else {
            output
        };
        // A `Result` that the function writes itself keeps its error as written, also where a bound
        // fixes that type.
        error_of_result(tcx, tcx.erase_and_anonymize_regions(returned))
            .or_else(|| error_of_result(tcx, normalized_under(tcx, returned, function)?))
    }
}

/// Compares the trait with the one of `cgp-error` by its name and its crate.
#[cgp_impl(new RecognizeErrorTraitByCrate)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ErrorTraitRecognizer {
    fn is_error_type_trait(&self, trait_did: DefId) -> bool {
        is_cgp_item(self.tcx(), trait_did, HAS_ERROR_TYPE_TRAIT, CGP_ERROR_CRATE)
    }
}

/// Reads the trait clauses of the impl.
#[cgp_impl(new ReadRaiseClauses)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> RaisedSourceLister {
    fn raised_sources(&self, impl_did: DefId, with_context: bool) -> Vec<Ty> {
        let tcx = self.tcx();
        let trait_name = if with_context {
            CAN_RAISE_ERROR_WITH_CONTEXT_TRAIT
        } else {
            CAN_RAISE_ERROR_TRAIT
        };
        tcx.clauses_of(impl_did)
            .clauses
            .iter()
            .filter_map(|(clause, _)| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause).trait_ref)
            .filter(|trait_ref| is_cgp_item(tcx, trait_ref.def_id, trait_name, CGP_ERROR_CRATE))
            .filter_map(|trait_ref| trait_ref.args.types().nth(1))
            .map(|source| tcx.erase_and_anonymize_regions(source))
            .collect()
    }
}

/// Finds the `LogFields::new(__CGP_LOG_KEYS, &[…])` that `#[handle_log]` writes for each log call.
/// The macro spans what it writes on the call's `!`, as the caret is.
#[cgp_impl(new ReadLogCalls)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasSpanType.{Span = Span},
    HasTyType.{Ty = Ty<'tcx>},
    HasBodySiteType.{open BodySite},
    HasLogCallTypes.{open LogCall, open LogField},
)]
impl<'tcx> LogCallLister {
    fn log_calls_at(&self, caret: Span) -> Vec<LogCall> {
        let tcx = self.tcx();
        local_body_exprs(tcx)
            .filter(|expr| is_same_place(expr.span, caret))
            .filter_map(|expr| {
                let (keys, values) = recorded_fields(tcx, expr)?;
                let fields = keys.into_iter().zip(values);
                let site: BodySite = body_site(tcx, expr.hir_id);
                Some(LogCall {
                    site,
                    fields: fields
                        .filter_map(|(key, value)| {
                            let value = log_value_cast(tcx, value)?;
                            let ty = field_value_ty(tcx, value);
                            let ty = ty.map(|ty| settled_ty(tcx, ty, site.function).peel_refs());
                            let is_variable_of_key = is_variable_named(tcx, value, &key);
                            Some(LogField {
                                key,
                                ty,
                                is_variable_of_key,
                            })
                        })
                        .collect(),
                })
            })
            .collect()
    }
}

/// What `ty` stands for under the bounds of `function`. It stays as it is written when the solver
/// cannot settle it, and when it stands for a type with a hidden definition in it, or with an inner
/// item of a `#[cgp_module]`, such as the struct `transfers_types::Amount<…>` for the `Amount` of
/// the program.
fn settled_ty<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>, function: DefId) -> Ty<'tcx> {
    let is_hidden = |part: ty::GenericArg<'tcx>| {
        let definition = part.as_type().and_then(Ty::ty_adt_def);
        definition.is_some_and(|definition| {
            let did = definition.did();
            tcx.is_doc_hidden(did)
                || tcx
                    .opt_parent(did)
                    .is_some_and(|module| is_inner_module(tcx, module))
        })
    };
    normalized_under(tcx, ty, function)
        .filter(|settled| !settled.walk().any(is_hidden))
        .unwrap_or(ty)
}

/// Whether `module` has the form of the one that `#[cgp_module]` puts into a module of the program
/// for its types: hidden, and named after the module around it. A module that the program hides
/// itself has another name.
fn is_inner_module(tcx: TyCtxt<'_>, module: DefId) -> bool {
    let is_named_after = |outer: DefId| {
        let name = tcx.opt_item_name(module);
        let outer = tcx.opt_item_name(outer);
        name.zip(outer).is_some_and(|(name, outer)| {
            name.as_str().strip_suffix(INNER_MODULE_ENDING) == Some(outer.as_str())
        })
    };
    tcx.is_doc_hidden(module) && tcx.opt_parent(module).is_some_and(is_named_after)
}

/// Whether `span` and `caret` cover the same text by the same macro call of the program, or by
/// none. Everything that is written for one log call shares its `!`. An incremental compilation
/// marks a place with the item around it, and the marks are left out.
fn is_same_place(span: Span, caret: Span) -> bool {
    let call_site = |span: Span| span.source_callsite().with_parent(None);
    (span.lo(), span.hi()) == (caret.lo(), caret.hi()) && call_site(span) == call_site(caret)
}

/// The keys and the values that `expr` puts together, when it is a call with the `__CGP_LOG_KEYS`
/// const and a list. `None` for any other expression.
fn recorded_fields<'tcx>(
    tcx: TyCtxt<'tcx>,
    expr: &Expr<'tcx>,
) -> Option<(Vec<String>, &'tcx [Expr<'tcx>])> {
    let ExprKind::Call(_, [keys, values]) = expr.kind else {
        return None;
    };
    let ExprKind::Path(QPath::Resolved(None, path)) = keys.kind else {
        return None;
    };
    let Res::Def(DefKind::Const, const_did) = path.res else {
        return None;
    };
    let const_did = const_did.as_local()?;
    if tcx.item_name(const_did).as_str() != LOG_KEYS_CONST {
        return None;
    }
    let keys = referenced_array(tcx.hir_body_owned_by(const_did).value)?;
    let keys: Option<_> = keys.iter().map(string_literal).collect();
    Some((keys?, referenced_array(values)?))
}

/// The items of `expr` when it is a reference to an array, `&[…]`.
fn referenced_array<'tcx>(expr: &Expr<'tcx>) -> Option<&'tcx [Expr<'tcx>]> {
    let ExprKind::AddrOf(_, _, array) = expr.kind else {
        return None;
    };
    match array.kind {
        ExprKind::Array(items) => Some(items),
        _ => None,
    }
}

/// The value of the field that `expr` casts to `cgp-log-extra`'s `LogValue`, or `None` for any
/// other expression, such as the cast of a shorthand. The value is the expression that the binding
/// takes a reference to, the field's own.
fn log_value_cast<'tcx>(tcx: TyCtxt<'tcx>, expr: &Expr<'tcx>) -> Option<&'tcx Expr<'tcx>> {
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
    let Node::LetStmt(local) = tcx.parent_hir_node(local_binding(binding)?) else {
        return None;
    };
    match local.init?.kind {
        ExprKind::AddrOf(_, _, value) => Some(value),
        _ => None,
    }
}

/// The type of a log field's value, as the source writes it. A name that a parameter of the
/// function binds takes the type that the function declares, also one of an abstract type that
/// `#[use_type]` writes. Any other expression, a closure's parameter included, takes the type the
/// typer reads. `None` when the typer reads none, or leaves part of it unknown. Lifetimes are
/// erased.
fn field_value_ty<'tcx>(tcx: TyCtxt<'tcx>, value: &Expr<'tcx>) -> Option<Ty<'tcx>> {
    if let Some(ty) = local_binding(value).and_then(|name| param_name_ty(tcx, name)) {
        return Some(ty);
    }
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let typer = ExprTyper::new(&infcx);
    let ty = typer.resolve(typer.ty(value)?);
    (!ty.has_non_region_infer()).then(|| tcx.erase_and_anonymize_regions(ty))
}

/// Whether `value` is the variable, the constant, or the static `name`. A reference to it counts,
/// and so does what it refers to, `*name`. The value behind a pointer type, such as a guard, is
/// another one than the pointer that has the name.
fn is_variable_named<'tcx>(tcx: TyCtxt<'tcx>, value: &Expr<'tcx>, name: &str) -> bool {
    match value.kind {
        ExprKind::AddrOf(_, _, inner) => is_variable_named(tcx, inner, name),
        ExprKind::Unary(UnOp::Deref, inner) => {
            field_value_ty(tcx, inner).is_some_and(Ty::is_ref)
                && is_variable_named(tcx, inner, name)
        }
        ExprKind::Path(QPath::Resolved(None, path)) => {
            let is_value = matches!(
                path.res,
                Res::Local(_)
                    | Res::Def(
                        DefKind::Const | DefKind::Static { .. } | DefKind::ConstParam,
                        _
                    )
            );
            matches!(path.segments, [only] if is_value && only.ident.as_str() == name)
        }
        _ => false,
    }
}

/// The text of `expr` when it is a string literal, as each key that the macro writes is.
fn string_literal(expr: &Expr<'_>) -> Option<String> {
    match expr.kind {
        ExprKind::Lit(lit) => match lit.node {
            LitKind::Str(text, _) => Some(text.to_string()),
            _ => None,
        },
        _ => None,
    }
}

/// Asks the trait solver in the function's environment.
#[cgp_impl(new AskSolverForLogValue)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> LogValueChecker {
    fn is_log_value(&self, ty: Ty, function: DefId) -> bool {
        let tcx = self.tcx();
        find_cgp_trait(tcx, LOG_VALUE_TRAIT, CGP_LOG_EXTRA_CRATE)
            .is_some_and(|log_value| holds_under(tcx, bound(tcx, log_value, ty), function))
    }
}

/// Asks the trait solver for the standard traits, in an empty environment.
#[cgp_impl(new AskSolverForFormatting)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> FormattingChecker {
    fn implements_debug(&self, ty: Ty) -> bool {
        implements_diagnostic_trait(self.tcx(), sym::Debug, ty)
    }

    fn implements_display(&self, ty: Ty) -> bool {
        implements_diagnostic_trait(self.tcx(), sym::Display, ty)
    }
}

/// Whether `ty` implements the standard trait that the diagnostic item `name` names, such as
/// `Debug` or `Display`.
fn implements_diagnostic_trait<'tcx>(tcx: TyCtxt<'tcx>, name: Symbol, ty: Ty<'tcx>) -> bool {
    tcx.get_diagnostic_item(name)
        .is_some_and(|did| holds(tcx, bound(tcx, did, ty)))
}

/// The bound of `ty` by the trait `trait_did`, which takes no argument.
fn bound<'tcx>(tcx: TyCtxt<'tcx>, trait_did: DefId, ty: Ty<'tcx>) -> ty::PolyTraitClause<'tcx> {
    ty::Binder::dummy(ty::TraitRef::new(tcx, trait_did, [ty])).upcast(tcx)
}

/// Reads the kind of the compiler's type.
#[cgp_impl(new ReadAliasKind)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasWrittenAliasType.{open WrittenAlias},
)]
impl<'tcx> WrittenAliasReader {
    fn written_alias(&self, ty: Ty) -> Option<WrittenAlias> {
        let ty::Alias(_, alias) = ty.kind() else {
            return None;
        };
        let ty::AliasTyKind::Projection { def_id } = alias.kind else {
            return Some(WrittenAlias::Other);
        };
        Some(WrittenAlias::Associated {
            item: def_id,
            trait_did: self.tcx().parent(def_id),
            self_ty: alias.self_ty(),
        })
    }
}
