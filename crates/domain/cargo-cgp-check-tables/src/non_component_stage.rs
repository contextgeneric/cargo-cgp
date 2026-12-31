//! The stage for a check entry that names a type which is no component's key.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{
    CheckMistake, ClassifyCheckOfNonComponent, ReportCheckMistake, ReportedTable,
    unmet_requirement_in_text,
};

/// Reports a check entry that names a type which is no component's key, from the `E0277` of the
/// check.
#[cgp_impl(new CheckOfNonComponentStage)]
#[uses(ReportCheckMistake, CanReadDiagnostic)]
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
            FactCx: ClassifyCheckOfNonComponent
                        + HasSpanType<Span = Span>
                        + HasDefIdType<DefId = DefId>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let unmet = Self::main_message(diag).and_then(unmet_requirement_in_text);
        let (check_trait, mistake) = self
            .fact_cx(handle?)
            .classify_check_of_non_component(caret, unmet)?;
        Some(self.report_check_mistake(
            ReportedTable::CheckTrait(check_trait),
            CheckMistake::CheckOfNonComponent(mistake),
        ))
    }
}
