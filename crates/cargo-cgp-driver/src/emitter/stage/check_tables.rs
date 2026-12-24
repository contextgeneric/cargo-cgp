//! The stage for an entry that a check table lists twice.

use cargo_cgp_check_tables::{CheckMistake, ReportCheckMistake};
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasReshapeType, Stage, StageComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect::detect_duplicate_check;

/// Reports a check table that lists one entry twice, from the `E0119` between its two identical
/// check impls. One that `delegate_and_check_components!` wrote is dropped, since the wiring
/// conflict states the mistake.
#[cgp_impl(new DuplicateCheckStage)]
#[uses(ReportCheckMistake, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(119) {
            return None;
        }
        match detect_duplicate_check(tcx?, Self::primary_span(diag)?)? {
            Claim::Drop => Some(Claim::Drop),
            Claim::Take(mistake) => {
                Some(self.report_check_mistake(CheckMistake::DuplicateCheck(mistake)))
            }
        }
    }
}
