//! The stage for an entry that a check table repeats.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{CheckMistake, ClassifyDuplicateCheck, ReportCheckMistake, named_conflict_in_text};

/// Reports a check table that repeats an entry, from the `E0119` between its two identical
/// check impls. One that `delegate_and_check_components!` wrote is dropped, since the wiring
/// conflict states the mistake. One on a check that the program writes itself is left.
#[cgp_impl(new DuplicateCheckStage)]
#[uses(ReportCheckMistake, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyDuplicateCheck + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(119) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let conflict = Self::main_message(diag)
            .map(named_conflict_in_text)
            .unwrap_or_default();
        let claim = self
            .fact_cx(handle?)
            .classify_duplicate_check(caret, conflict)?;
        match claim {
            Claim::Drop => Some(Claim::Drop),
            Claim::Take(mistake) => {
                Some(self.report_check_mistake(CheckMistake::DuplicateCheck(mistake)))
            }
        }
    }
}
