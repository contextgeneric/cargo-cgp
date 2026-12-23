//! The stage for an impl beside a `#[cgp_auto_dispatch]` trait's blanket impl.

use cargo_cgp_error_processing::{Claim, ClassPlan};
use rustc_errors::DiagInner;
use rustc_errors::codes::E0119;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{Reshape, SpanPolicy};

/// Reword the `E0119` between a hand-written impl of a `#[cgp_auto_dispatch]` trait and the
/// macro's blanket impl as `[CGP-E023]`, keeping rustc's two carets. rustc names neither the macro
/// nor a fix. Its notes, for `Nil` or a foreign type, say only that an upstream crate may add a
/// trait. The detector names both impls by `DefId`, so a conflict between two impls the program
/// wrote keeps rustc's error.
pub fn auto_dispatch_overlap(tcx: Option<TyCtxt<'_>>, diag: &DiagInner) -> Option<Claim<Reshape>> {
    if diag.code != Some(E0119) {
        return None;
    }
    let tcx = tcx?;
    let spans: Vec<Span> = diag
        .span
        .span_labels()
        .into_iter()
        .map(|label| label.span)
        .chain(diag.span.primary_span())
        .collect();
    let overlap = detect::classify_auto_dispatch_overlap(tcx, &spans)?;
    Some(Claim::Take(Reshape::new(
        ClassPlan::auto_dispatch_overlap(&overlap),
        SpanPolicy::Keep,
    )))
}
