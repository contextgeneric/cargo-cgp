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
use rustc_hir::{Expr, ExprKind, MatchSource};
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
