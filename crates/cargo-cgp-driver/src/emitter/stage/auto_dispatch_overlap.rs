//! The stage for an impl beside a `#[cgp_auto_dispatch]` trait's blanket impl.

use cargo_cgp_claim::Claim;
use cargo_cgp_dispatch_overlaps::AutoDispatchOverlap;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{
    CanReadDiagnostic, CanReadSpans, HasDiagnosticType, HasReshapeType, ReshapeOf, Stage,
    StageComponent,
};

/// Rewords the `E0119` between a hand-written impl of a `#[cgp_auto_dispatch]` trait and the
/// macro's blanket impl as `[CGP-E023]`, keeping rustc's two carets. rustc names neither the macro
/// nor a fix. Its notes, for `Nil` or a foreign type, say only that an upstream crate may add a
/// trait. The detector names both impls by `DefId`, so a conflict between two impls the program
/// wrote keeps rustc's error.
#[cgp_impl(new AutoDispatchOverlapStage)]
#[uses(CanReadDiagnostic, CanReadSpans, CanPlanClass<AutoDispatchOverlap>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(119) {
            return None;
        }
        let overlap = detect::classify_auto_dispatch_overlap(tcx?, &Self::labelled_spans(diag))?;
        Some(Claim::Take(self.reshape_of(&overlap)))
    }
}
