//! The stage for a builder step that a composite calls out of its chain's order.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_signals::{behind_pointers, is_unbounded_type_param_item_text};
use cargo_cgp_stage::{
    CanReadArgument, CanReadDiagnostic, CanSearchMessages, HasDiagnosticType, HasFactCx,
    HasReshapeType, ReshapeClass, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{ClassifyCompositeStepOutOfOrder, CompositeStepOutOfOrder};

/// Rewords the `E0599` of a `#[cgp_builder]` body that calls a builder step too early. The body
/// runs the step on an earlier step's output, as its `#[use_builder]` chain declares, before that
/// earlier step. rustc names only the type parameter that lacks the method. The reshape
/// `[CGP-E072]` names the earlier step and keeps the caret on the call. A step that the body has
/// run already is reworded too. The stage is gated to the unbounded-type-parameter help that this
/// `E0599` carries, as the stage of an undeclared trait is. The message's own argument gives the
/// parameter, which says how far the body has come. [`ClassifyCompositeStepOutOfOrder`] confirms it
/// structurally.
#[cgp_impl(new CompositeStepOutOfOrderStage)]
#[uses(
    CanReadArgument,
    CanReadDiagnostic,
    CanSearchMessages,
    CanHelpClass<CompositeStepOutOfOrder>,
    CanPlanClass<CompositeStepOutOfOrder>,
)]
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
        if Self::code(diag) != Some(599)
            || !Self::has_text(diag, &is_unbounded_type_param_item_text)
        {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let receiver = behind_pointers(Self::argument(diag, "ty")?);
        let out_of_order = self
            .fact_cx(handle?)
            .classify_composite_step_out_of_order(caret, receiver)?;
        Some(Claim::Take(self.reshape_class(&out_of_order)))
    }
}
