//! The stage for a getter's owned return that is not `Copy`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_stage::{
    CanReadDiagnostic, CanSearchMessages, HasDiagnosticType, HasFactCx, HasReshapeType,
    ReshapeClass, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{
    ClassifyGetterReturnsNonCopy, GetterReturnsNonCopy, is_copy_bound_text, is_copy_value_note_text,
};

/// Rewords the `E0277` of a getter macro's `copy_value` call on a getter's owned return. The
/// return's type is not `Copy`. rustc names only the type, at the attribute, with a note on
/// `copy_value`'s bound. The reshape `[CGP-E071]` names the getter and keeps the caret. Gated to an
/// unmet `Copy` bound's message with a note on a function `copy_value`, so the crate's bodies are
/// walked only for one. [`ClassifyGetterReturnsNonCopy`] confirms it structurally.
#[cgp_impl(new GetterReturnsNonCopyStage)]
#[uses(
    CanReadDiagnostic,
    CanSearchMessages,
    CanHelpClass<GetterReturnsNonCopy>,
    CanPlanClass<GetterReturnsNonCopy>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyGetterReturnsNonCopy + HasSpanType<Span = Span>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277)
            || !Self::main_message(diag).is_some_and(is_copy_bound_text)
            || !Self::has_message(diag, &is_copy_value_note_text)
        {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let mistake = self
            .fact_cx(handle?)
            .classify_getter_returns_non_copy(caret)?;
        Some(Claim::Take(self.reshape_class(&mistake)))
    }
}
