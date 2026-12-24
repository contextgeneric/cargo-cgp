//! The stages for the mistakes in a check table, which share a memory of those reported.

use cargo_cgp_check_tables::{CheckMistake, DuplicateCheckTrait};
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_stage::{
    CanReadArgument, CanReadDiagnostic, CanReadSpans, HasDiagnosticType, HasFactCx, HasReshapeType,
    ReshapeOf, Stage, StageComponent, report_once,
};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect::{
    CanReadCheckMacro, ClassifyCheckAtUnitParameters, check_trait_name, detect_duplicate_check,
};

/// The mistakes in check tables already reported.
#[cgp_auto_getter]
pub trait HasReportedCheckMistakes {
    /// The mistakes, in the order reported.
    fn reported_check_mistakes(&mut self) -> &mut Vec<CheckMistake>;
}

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

/// Reports two check tables whose check traits share a name, from the `E0428` on the later trait.
/// Name resolution reports it, so the stage builds no fact context, and asks its own context alone
/// which macro wrote each definition. The name is an argument of rustc's message, and the one
/// secondary label is the earlier definition. A check trait is the only item that a check macro
/// spans on its own code, so a definition from its expansion is one. A trait of the program's own,
/// and the struct of a nested table, which is spanned on the name that the program writes, keep
/// rustc's error.
#[cgp_impl(new DuplicateCheckTraitStage)]
#[uses(
    ReportCheckMistake,
    CanReadDiagnostic,
    CanReadArgument,
    CanReadSpans,
    CanReadCheckMacro
)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn run_stage(&mut self, _handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(428) {
            return None;
        }
        let name = Self::argument(diag, "name")?;
        let first = self.check_macro_at(Self::secondary_span(diag)?)?;
        let second = self.check_macro_at(Self::primary_span(diag)?)?;
        let mistake = DuplicateCheckTrait {
            name: check_trait_name(name, &first, &second),
            first,
            second,
        };
        Some(self.report_check_mistake(CheckMistake::DuplicateCheckTrait(mistake)))
    }
}

/// Reports a check entry that names no parameters for a component that takes some, from the `E0277`
/// of the check at the unit parameters.
#[cgp_impl(new CheckAtUnitParametersStage)]
#[uses(ReportCheckMistake, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyCheckAtUnitParameters + HasSpanType<Span = Span>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let mistake = self
            .fact_cx(handle?)
            .classify_check_at_unit_parameters(caret)?;
        Some(self.report_check_mistake(CheckMistake::CheckAtUnitParameters(mistake)))
    }
}

/// The claim on a mistake in a check table: its reshape, or a drop when the context holds it as
/// reported already.
#[cgp_fn]
#[uses(HasReportedCheckMistakes, CanPlanClass<CheckMistake>)]
#[use_type(HasReshapeType.Reshape)]
pub fn report_check_mistake(&mut self, mistake: CheckMistake) -> Claim<Reshape> {
    let reshape = self.reshape_of(&mistake);
    report_once(self.reported_check_mistakes(), mistake, reshape)
}
