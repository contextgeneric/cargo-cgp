//! The stage for a provider trait named in `#[uses(…)]`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeClass, Stage,
    StageComponent,
};
use cgp::prelude::*;

use crate::{ClassifyProviderTraitInUses, ProviderTraitInUses};

/// Rewords the `E0107` that `#[uses(AreaCalculator)]` produces, where a dependency names the
/// provider trait in place of its consumer trait. rustc reports the provider trait one argument
/// short and suggests the generated `__Context__`, or a generic component's parameter; the reshape
/// names the consumer trait to declare and keeps the caret on the trait name.
#[cgp_impl(new ProviderTraitInUsesStage)]
#[uses(CanReadDiagnostic, CanHelpClass<ProviderTraitInUses>, CanPlanClass<ProviderTraitInUses>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyProviderTraitInUses + HasSpanType<Span = Span>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(107) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let misuse = self
            .fact_cx(handle?)
            .classify_provider_trait_in_uses(caret)?;
        Some(Claim::Take(self.reshape_class(&misuse)))
    }
}
