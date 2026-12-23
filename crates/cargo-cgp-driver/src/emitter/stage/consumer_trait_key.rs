//! The stage for a consumer trait written as a wiring key.

use cargo_cgp_error_processing::{Claim, ClassPlan, SpanPolicy, UnresolvedWiringName};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{
    CanReadDiagnostic, HasDiagnosticType, HasReshapeType, HasSpanType, Stage, StageComponent,
};

/// Rewords the `E0782` a consumer trait as a wiring key produces. rustc reports a trait where a
/// type belongs and suggests `dyn`; the reshape names the component the key should be.
#[cgp_impl(new ConsumerTraitAsKeyStage)]
#[uses(CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(782) {
            return None;
        }
        let name = detect::detect_consumer_trait_as_key(tcx?, Self::primary_span(diag)?)?;
        Some(Claim::Take(Self::new_reshape(
            ClassPlan::unresolved_wiring_name(&UnresolvedWiringName::ConsumerTraitAsKey(name)),
            SpanPolicy::Primary,
        )))
    }
}
