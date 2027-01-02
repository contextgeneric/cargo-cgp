//! The stage for a module type without its context.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_stage::{
    CanReadDiagnostic, CanSearchMessages, HasDiagnosticType, HasFactCx, HasReshapeType,
    ReshapeClass, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{ClassifyModuleTypeWithoutContext, ModuleTypeWithoutContext, is_context_of_alias_text};

/// Reports a type of a module that a body names without its context (`[CGP-E074]`).
#[cgp_impl(new ModuleTypeWithoutContextStage)]
#[uses(
    CanReadDiagnostic,
    CanSearchMessages,
    CanHelpClass<ModuleTypeWithoutContext>,
    CanPlanClass<ModuleTypeWithoutContext>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyModuleTypeWithoutContext + HasSpanType<Span = Span>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(284) || !Self::has_text(diag, &is_context_of_alias_text) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let mistake = self
            .fact_cx(handle?)
            .classify_module_type_without_context(caret)?;
        Some(Claim::Take(self.reshape_class(&mistake)))
    }
}
