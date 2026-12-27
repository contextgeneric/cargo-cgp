//! The stage for two wiring entries that conflict.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_signals::conflicting_type_in_text;
use cargo_cgp_stage::{
    CanReadDiagnostic, CanReadSpans, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeClass,
    Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{ClassifyWiringConflict, WiringConflict, conflict_trait_of};

/// Handles the `E0119`s that two conflicting entries of `delegate_components!` or `cgp_namespace!`
/// give as one logical error. The one on their `IsProviderFor` impls is dropped, and the one on the
/// entries themselves is reworded to name the colliding keys, keeping rustc's two carets. The
/// message tells which of the two an error is, and the decision verifies that genuine CGP impls sit
/// at the caret before either is claimed.
#[cgp_impl(new WiringConflictStage)]
#[uses(CanReadDiagnostic, CanReadSpans, CanHelpClass<WiringConflict>, CanPlanClass<WiringConflict>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyWiringConflict + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(119) {
            return None;
        }
        let message = Self::main_message(diag)?;
        let caret = Self::primary_span(diag)?;
        let claim = self.fact_cx(handle?).classify_wiring_conflict(
            conflict_trait_of(message),
            caret,
            &Self::labelled_spans(diag),
            conflicting_type_in_text(message),
        )?;
        Some(claim.map(|conflict| self.reshape_class(&conflict)))
    }
}
