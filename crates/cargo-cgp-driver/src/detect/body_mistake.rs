//! Detecting a mistake in a body that `#[handle_error]` or `#[handle_log]` rewrites
//! (`[CGP-E080]` to `[CGP-E083]`).
//!
//! Each detector reads the signal's facts and leaves the choice of the code to the rustc-free
//! [`body_mistake`].
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/driver/diagnostic-reshapes.md`.

use cargo_cgp_error_processing::{
    BodyMistake, BodyMistakeFacts, BodyMistakeKind, BodySignal, body_mistake,
};
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{Expr, ExprKind, GenericArg, MatchSource, QPath};
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _, TypingMode};
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::config::CGP_ERROR_CRATE;
use crate::resolve::label::render_ty;
use crate::resolve::query::{
    ExprTyper, enclosing_trait_impl, is_cgp_definition_impl, is_cgp_item, local_body_exprs,
};

/// The trait whose `Error` is the context's abstract error type.
const HAS_ERROR_TYPE_TRAIT: &str = "HasErrorType";

/// The raise traits whose bound declares a source type for `.raise_error()`.
const RAISE_TRAITS: [&str; 2] = ["CanRaiseErrorWithContext", "CanRaiseError"];

/// Recognize the `E0277` of a `?` on a foreign error in a host's body, whose caret is the `?` at
/// `primary_span`, and recover the error it cannot convert, or `None` for any other diagnostic.
///
/// Postcondition: `Some` only when all of these hold:
/// - a `?` desugaring ends at `primary_span`, in a method of an impl that `#[cgp_fn]`,
///   `#[cgp_impl]`, or `#[cgp_module]` lowered;
/// - the method returns a `Result` whose error is the projection `HasErrorType::Error` of
///   `cgp-error` on a type parameter, the impl's context;
/// - the typer reads the `?`'s operand as a `Result` whose error type holds no inference variable.
///
/// The model's `declared` says whether a clause of the impl bounds a type by one of `cgp-error`'s
/// raise traits over that error type.
pub fn detect_question_mark_on_foreign_error(
    tcx: TyCtxt<'_>,
    primary_span: Span,
) -> Option<BodyMistake> {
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
    let method = tcx.hir_enclosing_body_owner(try_expr.hir_id).to_def_id();
    let impl_did = enclosing_trait_impl(tcx, method)?;
    let source = result_error_type(tcx, operand);
    let facts = BodyMistakeFacts {
        signal: BodySignal::QuestionMarkConversion,
        in_host_body: is_cgp_definition_impl(tcx, impl_did),
        confirmed: returns_abstract_error(tcx, method) && source.is_some(),
    };
    match (body_mistake(facts)?, source) {
        (BodyMistakeKind::QuestionMarkOnForeignError, Some(source)) => {
            Some(BodyMistake::QuestionMarkOnForeignError {
                source: render_ty(tcx, source),
                declared: declares_raise_of(tcx, impl_did, source),
            })
        }
        _ => None,
    }
}

/// Recognize the `E0277` of an untyped `.raise_error()` in a host's body, whose caret is the
/// magic method at `primary_span`, and recover the function and the receiver's error type, or
/// `None` for any other diagnostic.
///
/// Postcondition: `Some` only when all of these hold:
/// - a call at `primary_span` calls an associated function of `cgp-error`'s
///   `CanRaiseErrorWithContext` or `CanRaiseError` through a qualified path whose trait segment
///   writes its source type as `_`, the call `#[handle_error]` writes for an untyped
///   `.raise_error()`;
/// - the call sits in a method of an impl that `#[cgp_fn]`, `#[cgp_impl]`, or `#[cgp_module]`
///   lowered.
///
/// The model's `source` is the error type of the `match` that the magic method lowers to, in the
/// same body and overlapping the call, whose scrutinee is the method's receiver, when the typer
/// reads it.
pub fn detect_untyped_raise(tcx: TyCtxt<'_>, primary_span: Span) -> Option<BodyMistake> {
    let mut calls: Vec<&Expr<'_>> = local_body_exprs(tcx)
        .filter(|expr| expr.span.contains(primary_span))
        .filter(|expr| matches!(expr.kind, ExprKind::Call(callee, _) if is_untyped_raise_path(tcx, callee)))
        .collect();
    calls.sort_by_key(|expr| expr.span.hi() - expr.span.lo());
    let call = calls.into_iter().next()?;
    let method = tcx.hir_enclosing_body_owner(call.hir_id).to_def_id();
    let impl_did = enclosing_trait_impl(tcx, method)?;
    let facts = BodyMistakeFacts {
        signal: BodySignal::UntypedRaise,
        in_host_body: is_cgp_definition_impl(tcx, impl_did),
        confirmed: true,
    };
    let BodyMistakeKind::UntypedRaise = body_mistake(facts)? else {
        return None;
    };
    // The macro spans its `match` on the magic method's `.`, so the `match` overlaps the call
    // rather than containing it.
    let matched = local_body_exprs(tcx).find(|expr| {
        matches!(expr.kind, ExprKind::Match(_, _, MatchSource::Normal))
            && expr.span.overlaps(call.span)
            && tcx.hir_enclosing_body_owner(expr.hir_id).to_def_id() == method
    });
    let source = matched.and_then(|matched| match matched.kind {
        ExprKind::Match(scrutinee, _, _) => result_error_type(tcx, scrutinee),
        _ => None,
    });
    Some(BodyMistake::UntypedRaise {
        function: tcx.item_name(method).to_string(),
        source: source.map(|source| render_ty(tcx, source)),
    })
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

/// The error type of the `Result` that `expr` has, as the typer reads it, or `None` when the typer
/// does not read `expr` as a `Result` or leaves part of its error type unknown.
fn result_error_type<'tcx>(tcx: TyCtxt<'tcx>, expr: &Expr<'tcx>) -> Option<Ty<'tcx>> {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let typer = ExprTyper::new(&infcx);
    let ty = typer.resolve(typer.ty(expr)?);
    let ty::Adt(adt, args) = ty.kind() else {
        return None;
    };
    if !tcx.is_diagnostic_item(rustc_span::sym::Result, adt.did()) {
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
    if !tcx.is_diagnostic_item(rustc_span::sym::Result, adt.did()) {
        return false;
    }
    let ty::Alias(_, alias) = args.type_at(1).kind() else {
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
