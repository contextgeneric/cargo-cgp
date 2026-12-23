//! The stage for an overflow that follows from a wiring value that does not resolve.

use cargo_cgp_error_processing::Claim;
use cgp::prelude::*;
use rustc_errors::DiagInner;
use rustc_errors::codes::E0275;

use crate::emitter::name_resolution::is_unresolved_wiring_overflow;
use crate::emitter::pipeline::{
    CanReadUnprovableRequirements, HasDiagnosticType, HasReshapeType, Stage, StageComponent,
};

/// Drops an `E0275` overflow on a requirement that a wiring entry with an unresolved value left
/// unprovable, which the name-resolution pass recorded, since the entry's own error, already
/// reported at the value, explains it.
#[cgp_impl(new UnresolvedWiringOverflowStage)]
#[uses(CanReadUnprovableRequirements)]
#[use_type(HasDiagnosticType.{Diagnostic = DiagInner}, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn run_stage(&mut self, _handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        // The recorded requirements are copied out only for an overflow.
        if diag.code != Some(E0275) {
            return None;
        }
        is_unresolved_wiring_overflow(diag, &self.unprovable_requirements()).then_some(Claim::Drop)
    }
}
