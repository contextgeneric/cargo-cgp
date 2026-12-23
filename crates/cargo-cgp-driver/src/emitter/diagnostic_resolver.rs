//! The step after the stages, as a component.

use cgp::prelude::*;

use crate::emitter::pipeline::HasDiagnosticType;
use crate::emitter::stage::Resolution;

/// Deciding a diagnostic that no stage claimed, over a compiler handle such as `TyCtxt<'tcx>`.
#[cgp_component(DiagnosticResolver)]
#[use_type(HasDiagnosticType.Diagnostic)]
pub trait CanResolveDiagnostic<Handle> {
    /// Trace `diag` to its root causes and write their wording into it, or reword the wiring terms
    /// in it when it cannot be traced. The result says which of the two happened, or that `diag`
    /// restates a failure already shown.
    fn resolve_diagnostic(&self, handle: Option<Handle>, diag: &mut Diagnostic) -> Resolution;
}
