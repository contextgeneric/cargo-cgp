//! The stage for a consumer trait written as a wiring key.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeOf, Stage,
    StageComponent,
};
use cargo_cgp_wiring_names::ConsumerTraitAsKey;
use cgp::prelude::*;

use crate::detect::ClassifyConsumerTraitAsKey;

/// Rewords the `E0782` a consumer trait as a wiring key produces. rustc reports a trait where a
/// type belongs and suggests `dyn`; the reshape names the component the key should be.
#[cgp_impl(new ConsumerTraitAsKeyStage)]
#[uses(CanReadDiagnostic, CanPlanClass<ConsumerTraitAsKey>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyConsumerTraitAsKey + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(782) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let name = self
            .fact_cx(handle?)
            .classify_consumer_trait_as_key(caret)?;
        Some(Claim::Take(self.reshape_of(&name)))
    }
}
