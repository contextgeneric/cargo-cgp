//! The stage for an impl beside a `#[cgp_auto_dispatch]` trait's blanket impl.

use cargo_cgp_claim::Claim;
use cargo_cgp_dispatch_overlaps::AutoDispatchOverlap;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_stage::{
    CanReadDiagnostic, CanReadSpans, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeOf,
    Stage, StageComponent,
};
use cgp::prelude::*;

use crate::detect::ClassifyAutoDispatchOverlap;

/// Rewords the `E0119` between a hand-written impl of a `#[cgp_auto_dispatch]` trait and the
/// macro's blanket impl as `[CGP-E023]`, keeping rustc's two carets. rustc names neither the macro
/// nor a fix. Its notes, for `Nil` or a foreign type, say only that an upstream crate may add a
/// trait. [`ClassifyAutoDispatchOverlap`] looks for the two impls at the carets, so a conflict
/// between two impls the program wrote keeps rustc's error.
#[cgp_impl(new AutoDispatchOverlapStage)]
#[uses(CanReadDiagnostic, CanReadSpans, CanPlanClass<AutoDispatchOverlap>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyAutoDispatchOverlap + HasSpanType<Span = Span>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(119) {
            return None;
        }
        let overlap = self
            .fact_cx(handle?)
            .classify_auto_dispatch_overlap(&Self::labelled_spans(diag))?;
        Some(Claim::Take(self.reshape_of(&overlap)))
    }
}
