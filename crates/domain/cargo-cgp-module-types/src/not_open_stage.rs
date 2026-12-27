//! The stage for a module type that a definition does not open.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_stage::{
    CanReadDiagnostic, CanReadNotes, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeClass,
    Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{ClassifyModuleTypeNotOpen, ModuleTypeNotOpen, compared_types_in_text};

/// Reports the types of a module that a definition does not open (`[CGP-E073]`).
///
/// Every mismatch of two types is an `E0308`. The gate asks for a note with an associated type on
/// one side, so the types of the modules are listed only for such a one. The body is still checked
/// when the error arrives, so the decision reads the types off the note.
#[cgp_impl(new ModuleTypeNotOpenStage)]
#[uses(
    CanReadDiagnostic,
    CanReadNotes,
    CanHelpClass<ModuleTypeNotOpen>,
    CanPlanClass<ModuleTypeNotOpen>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self:
        for<'a> HasFactCx<'a, Handle, FactCx: ClassifyModuleTypeNotOpen + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(308) {
            return None;
        }
        let notes = Self::notes(diag);
        let (expected, found) = notes.iter().find_map(|note| compared_types_in_text(note))?;
        if !(expected.contains(" as ") || found.contains(" as ")) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let mistake = self
            .fact_cx(handle?)
            .classify_module_type_not_open(caret, expected, found)?;
        Some(Claim::Take(self.reshape_class(&mistake)))
    }
}
