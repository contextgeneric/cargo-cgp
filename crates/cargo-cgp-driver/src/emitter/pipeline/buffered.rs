//! What a stage does with what the emitter already holds, as components.

use cgp::prelude::*;

use crate::emitter::pipeline::HasDiagnosticType;

/// Changing the diagnostics already buffered.
#[cgp_component(BufferEditor)]
#[use_type(HasDiagnosticType.Diagnostic)]
pub trait CanEditBuffer {
    /// Drop every buffered diagnostic that `is_sibling` accepts, except a resolved failure, whose
    /// causes are its own.
    fn drop_where(&mut self, is_sibling: &dyn Fn(&Diagnostic) -> bool);
}

/// Reading the requirements that the name-resolution pass recorded.
#[cgp_component(UnprovableRequirementReader)]
pub trait CanReadUnprovableRequirements {
    /// The requirements that wiring entries with an unresolved value leave unprovable.
    fn unprovable_requirements(&self) -> Vec<String>;
}
