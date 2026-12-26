//! The stage for a check entry that names a type which is no component's key.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{CheckMistake, ClassifyCheckOfNonComponent, ReportCheckMistake};

/// Reports a check entry that names a type which is no component's key, from the `E0277` of the
/// check.
#[cgp_impl(new CheckOfNonComponentStage)]
#[uses(ReportCheckMistake, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyCheckOfNonComponent + HasSpanType<Span = Span>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let mistake = self
            .fact_cx(handle?)
            .classify_check_of_non_component(caret)?;
        Some(self.report_check_mistake(CheckMistake::CheckOfNonComponent(mistake)))
    }
}
