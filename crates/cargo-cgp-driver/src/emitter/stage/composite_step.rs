//! The stage for a builder step that a composite calls before its chain's earlier step.

use cargo_cgp_builder_mistakes::CompositeStepOutOfOrder;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_signals::is_unbounded_type_param_item_text;
use cargo_cgp_stage::{
    CanReadDiagnostic, CanSearchMessages, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeOf,
    Stage, StageComponent,
};
use cgp::prelude::*;

use crate::detect::ClassifyCompositeStepOutOfOrder;

/// Rewords the `E0599` of a `#[cgp_builder]` body that calls a builder step too early. The body
/// runs the step on an earlier step's output, as its `#[use_builder]` chain declares, before that
/// earlier step. rustc names only the type parameter that lacks the method. The reshape
/// `[CGP-E072]` names the earlier step and keeps the caret on the call. The stage is gated to the
/// unbounded-type-parameter help that this `E0599` carries, as the stage of an undeclared trait is.
/// [`ClassifyCompositeStepOutOfOrder`] confirms it structurally.
#[cgp_impl(new CompositeStepOutOfOrderStage)]
#[uses(CanReadDiagnostic, CanSearchMessages, CanPlanClass<CompositeStepOutOfOrder>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyCompositeStepOutOfOrder + HasSpanType<Span = Span>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(599) || !Self::has_text(diag, is_unbounded_type_param_item_text)
        {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let out_of_order = self
            .fact_cx(handle?)
            .classify_composite_step_out_of_order(caret)?;
        Some(Claim::Take(self.reshape_of(&out_of_order)))
    }
}
