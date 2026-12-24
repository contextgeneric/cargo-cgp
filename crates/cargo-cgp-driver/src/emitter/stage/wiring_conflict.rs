//! The stage for two wiring entries that conflict.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_stage::{
    CanReadDiagnostic, CanReadSpans, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeOf,
    Stage, StageComponent,
};
use cargo_cgp_wiring_conflicts::WiringConflict;
use cgp::prelude::*;

use crate::detect::{ClassifyWiringConflict, conflict_trait_of};

/// Handles the `E0119` a duplicate `delegate_components!` or `cgp_namespace!` entry produces as one
/// logical error. The redundant `IsProviderFor` half of the pair is dropped, and the
/// `DelegateComponent` half is reworded to name the colliding keys, keeping rustc's two carets. The
/// message text routes the shape, and the decision verifies that genuine CGP impls sit at the caret
/// before either fires.
#[cgp_impl(new WiringConflictStage)]
#[uses(CanReadDiagnostic, CanReadSpans, CanPlanClass<WiringConflict>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyWiringConflict + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(119) {
            return None;
        }
        let conflict_trait = conflict_trait_of(Self::main_message(diag)?);
        let caret = Self::primary_span(diag)?;
        let claim = self.fact_cx(handle?).classify_wiring_conflict(
            conflict_trait,
            caret,
            &Self::labelled_spans(diag),
        )?;
        Some(claim.map(|conflict| self.reshape_of(&conflict)))
    }
}
