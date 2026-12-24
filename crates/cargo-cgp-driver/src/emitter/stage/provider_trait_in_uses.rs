//! The stage for a provider trait named in `#[uses(…)]`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_trait_misuse::ProviderTraitInUses;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{
    CanReadDiagnostic, HasDiagnosticType, HasReshapeType, ReshapeOf, Stage, StageComponent,
};

/// Rewords the `E0107` that `#[uses(AreaCalculator)]` produces, where a dependency names the
/// provider trait in place of its consumer trait. rustc reports the provider trait one argument
/// short and suggests the generated `__Context__`, or a generic component's parameter; the reshape
/// names the consumer trait to declare and keeps the caret on the trait name.
#[cgp_impl(new ProviderTraitInUsesStage)]
#[uses(CanReadDiagnostic, CanPlanClass<ProviderTraitInUses>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(107) {
            return None;
        }
        let misuse = detect::detect_provider_trait_in_uses(tcx?, Self::primary_span(diag)?)?;
        Some(Claim::Take(self.reshape_of(&misuse)))
    }
}
