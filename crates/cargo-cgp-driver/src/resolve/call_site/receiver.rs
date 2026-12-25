//! Reading the context type off the call's receiver expression.

use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_exprs::ExprTyper;
use rustc_hir::Expr;
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _, TypingMode};
use rustc_span::Span;

/// The context type a call's receiver expression names: the *receiver* carries the context in a
/// consumer-method call, so this is the one source of it. [`ExprTyper`] reads the
/// receiver's type, and the receiver's policy then peels its references, since a consumer is
/// implemented on the ADT beneath them. `None` when the typer does not read the type, or reads it
/// only in part, and for a type that is no ADT. The lifetimes of the type are erased.
pub fn receiver_context<'tcx>(tcx: TyCtxt<'tcx>, expr: &Expr<'tcx>) -> Option<Ty<'tcx>> {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let typer = ExprTyper::new(&infcx);
    let ty = typer.resolve(typer.ty(expr)?).peel_refs();
    if ty.has_non_region_infer() || !matches!(ty.kind(), ty::Adt(..)) {
        return None;
    }
    Some(tcx.erase_and_anonymize_regions(ty))
}

/// The context types recovered from the *expressions* at the diagnostic's spans, each overlapping
/// expression's type read by the expression typer ([`receiver_context`]). This reaches a use-site
/// failure whose context is *not* on any struct-definition span but is the **value whose type
/// fails**: the argument of a call bounded on a trait (`greet_all(app)`), where the context
/// comes from `app`'s binding rather than from a span on `App`'s definition (rustc puts its "not
/// implemented for `App`" span on the `#[derive(HasField)]` attribute, outside the struct item).
/// Every expression whose ADT `receiver_context` reads contributes, innermost first. The caller
/// filters them to local ADTs, gates each on actually failing the trait, and takes the first that
/// resolves.
pub fn contexts_at_spans<'tcx>(tcx: TyCtxt<'tcx>, spans: &[Span]) -> Vec<Ty<'tcx>> {
    let mut exprs: Vec<_> = local_body_exprs(tcx)
        .filter(|expr| spans.iter().any(|span| span.overlaps(expr.span)))
        .collect();
    // The innermost expression comes first: it is the value whose type fails, and an expression
    // around it, such as `Holder(app)` for a `Holder<T: CanGreet>`, only passes the requirement on.
    exprs.sort_by_key(|expr| expr.span.hi() - expr.span.lo());
    exprs
        .into_iter()
        .filter_map(|expr| receiver_context(tcx, expr))
        .collect()
}
