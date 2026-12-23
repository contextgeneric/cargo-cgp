//! The component of one stage, over an abstract diagnostic and compiler handle.

use cargo_cgp_error_processing::Claim;
use cgp::prelude::*;

use crate::emitter::pipeline::HasReshapeType;

/// The type of a diagnostic: rustc's `DiagInner` on the emitter.
#[cgp_type]
pub trait HasDiagnosticType {
    /// A diagnostic.
    type Diagnostic;
}

/// The type of a source position.
#[cgp_type]
pub trait HasSpanType {
    /// A source position.
    type Span: Copy;
}

/// One stage: a class of mistake, or a consequence of one, over a compiler handle such as
/// `TyCtxt<'tcx>`. A stage is a type without state. What it remembers between diagnostics lives in
/// the context, behind an accessor trait of its own.
#[cgp_component(Stage)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
pub trait CanRunStage<Handle> {
    /// Record what `diag` shows, before any diagnostic of the analysis's queue is transformed. Most
    /// stages record nothing.
    fn collect_stage(&mut self, _handle: Option<Handle>, _diag: &Diagnostic) {}

    /// Decide `diag`: `None` leaves it to the next stage, `Claim::Drop` drops it as a consequence
    /// of a failure already reported, and `Claim::Take` reshapes it.
    ///
    /// A stage queries the compiler only after its gate admits the diagnostic, by its code and,
    /// where the code alone admits too much, by its message, since a query under an early-phase
    /// diagnostic re-enters the diagnostic lock.
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>>;
}
