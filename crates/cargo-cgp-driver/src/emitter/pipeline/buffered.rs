//! What a stage does with what the emitter already holds, as components.

use cargo_cgp_facts::HasSpanType;
use cgp::prelude::*;

use crate::emitter::pipeline::{HasDiagnosticType, HasReshapeType};

/// Changing the diagnostics already buffered.
#[cgp_component(BufferEditor)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
pub trait CanEditBuffer {
    /// Drop every buffered diagnostic that `is_sibling` accepts, except a resolved failure, whose
    /// causes are its own.
    fn drop_where(&mut self, is_sibling: &dyn Fn(&Diagnostic) -> bool);

    /// Write `reshape`'s wording and span into the first diagnostic buffered as it stands that
    /// `is_use` accepts, and drop the later ones it accepts. Returns the caret of the reshaped one,
    /// as it was. A pending diagnostic and a resolved failure are left alone, and a fix that
    /// `reshape` carries is not written.
    fn reshape_first(
        &mut self,
        is_use: &dyn Fn(&Diagnostic) -> bool,
        reshape: Reshape,
    ) -> Option<Span>;
}

/// Reading the requirements that the name-resolution pass recorded.
#[cgp_component(UnprovableRequirementReader)]
pub trait CanReadUnprovableRequirements {
    /// The requirements that wiring entries with an unresolved value leave unprovable.
    fn unprovable_requirements(&self) -> Vec<String>;
}
