//! The stage for the check of an entry that conflicts with another one.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_stage::{
    CanReadDiagnostic, CanReadSpans, HasDiagnosticType, HasFactCx, HasReshapeType, Stage,
    StageComponent,
};
use cgp::prelude::*;

use crate::{
    CheckMistake, ClassifyDuplicateCheck, ReportCheckMistake, ReportedTable, named_conflict_in_text,
};

/// Reports the check of an entry that conflicts with another impl of its check trait, from the
/// `E0119` between the two: its own repeat, the check of an entry that overlaps it, the check of
/// a provider that the table names again, or an impl that the program writes. One on an entry
/// that is wired twice as well is dropped, since the wiring conflict states the mistake. One on a
/// check that the program writes itself is left, and so is one on two providers that only
/// overlap.
#[cgp_impl(new DuplicateCheckStage)]
#[uses(ReportCheckMistake, CanReadDiagnostic, CanReadSpans)]
#[use_type(
    HasDiagnosticType.Diagnostic,
    HasSpanType.Span,
    HasDefIdType.DefId,
    HasReshapeType.Reshape,
)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyDuplicateCheck + HasSpanType<Span = Span> + HasDefIdType<DefId = DefId>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(119) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let conflict = Self::main_message(diag)
            .map(named_conflict_in_text)
            .unwrap_or_default();
        let claim = self.fact_cx(handle?).classify_duplicate_check(
            caret,
            Self::secondary_span(diag),
            conflict,
        )?;
        match claim {
            Claim::Drop => Some(Claim::Drop),
            Claim::Take((check_trait, mistake)) => Some(self.report_check_mistake(
                ReportedTable::CheckTrait(check_trait),
                CheckMistake::DuplicateCheck(mistake),
            )),
        }
    }
}
