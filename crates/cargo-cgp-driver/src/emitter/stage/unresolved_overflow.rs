//! The stage for an overflow that follows from a wiring value that does not resolve.

use cargo_cgp_claim::Claim;
use cargo_cgp_stage::{
    CanReadDiagnostic, CanReadUnprovableRequirements, HasDiagnosticType, HasReshapeType, Stage,
    StageComponent,
};
use cgp::prelude::*;

use crate::detect::is_unresolved_wiring_overflow;

/// Drops an `E0275` overflow on a requirement that a wiring entry with an unresolved value left
/// unprovable, which the name-resolution pass recorded, since the entry's own error, already
/// reported at the value, explains it.
#[cgp_impl(new UnresolvedWiringOverflowStage)]
#[uses(CanReadDiagnostic, CanReadUnprovableRequirements)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn run_stage(&mut self, _handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        // The recorded requirements are copied out only for an overflow.
        if Self::code(diag) != Some(275) {
            return None;
        }
        let message = Self::main_message(diag)?;
        is_unresolved_wiring_overflow(message, &self.unprovable_requirements())
            .then_some(Claim::Drop)
    }
}
