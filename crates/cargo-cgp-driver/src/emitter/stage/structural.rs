//! The stages for the structural mistakes in a wiring or its checks.
//!
//! One mistake can produce several errors: a loop's key and value variables, or each parameter of
//! an entry, are unconstrained in the entry and in its `IsProviderFor` twin. So the stages of check
//! tables share a memory of the mistakes reported, and so do those of entries' generic parameters.

use cargo_cgp_error_processing::{CheckMistake, Claim, ClassPlan, EntryMistake, SpanPolicy};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{
    CanReadArgument, CanReadDiagnostic, CanReadSpans, HasDiagnosticType, HasSpanType, Reshape,
    Stage, StageComponent,
};

/// The mistakes in check tables already reported.
#[cgp_auto_getter]
pub trait HasReportedCheckMistakes {
    /// The mistakes, in the order reported.
    fn reported_check_mistakes(&mut self) -> &mut Vec<CheckMistake>;
}

/// The mistakes in entries' generic parameters already reported.
#[cgp_auto_getter]
pub trait HasReportedEntryMistakes {
    /// The mistakes, in the order reported.
    fn reported_entry_mistakes(&mut self) -> &mut Vec<EntryMistake>;
}

/// Reports a check table that lists one entry twice, from the `E0119` between its two identical
/// check impls. One that `delegate_and_check_components!` wrote is dropped, since the wiring
/// conflict states the mistake.
#[cgp_impl(new DuplicateCheckStage)]
#[uses(HasReportedCheckMistakes, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(119) {
            return None;
        }
        match detect::detect_duplicate_check(tcx?, Self::primary_span(diag)?)? {
            Claim::Drop => Some(Claim::Drop),
            Claim::Take(mistake) => Some(report_check_mistake(
                self.reported_check_mistakes(),
                CheckMistake::DuplicateCheck(mistake),
            )),
        }
    }
}

/// Reports two check tables whose check traits share a name, from the `E0428` on the later trait.
/// Name resolution reports it, so the stage queries nothing. The name is an argument of rustc's
/// message, and the one secondary label is the earlier definition.
#[cgp_impl(new DuplicateCheckTraitStage)]
#[uses(
    HasReportedCheckMistakes,
    CanReadDiagnostic,
    CanReadArgument,
    CanReadSpans
)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
impl<Handle> Stage<Handle> {
    fn run_stage(&mut self, _handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(428) {
            return None;
        }
        let mistake = detect::detect_duplicate_check_trait(
            Self::argument(diag, "name")?,
            Self::secondary_span(diag)?,
            Self::primary_span(diag)?,
        )?;
        Some(report_check_mistake(
            self.reported_check_mistakes(),
            CheckMistake::DuplicateCheckTrait(mistake),
        ))
    }
}

/// Reports a check entry that names no parameters for a component that takes some, from the `E0277`
/// of the check at the unit parameters.
#[cgp_impl(new CheckAtUnitParametersStage)]
#[uses(HasReportedCheckMistakes, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277) {
            return None;
        }
        let mistake = detect::detect_check_at_unit_parameters(tcx?, Self::primary_span(diag)?)?;
        Some(report_check_mistake(
            self.reported_check_mistakes(),
            CheckMistake::CheckAtUnitParameters(mistake),
        ))
    }
}

/// Reports a `for` loop in a wiring whose key does not use its variable, from the `E0207` on it.
#[cgp_impl(new LoopKeyStage)]
#[uses(HasReportedEntryMistakes, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(207) {
            return None;
        }
        let mistake = detect::detect_loop_key_without_variable(tcx?, Self::primary_span(diag)?)?;
        Some(report_entry_mistake(
            self.reported_entry_mistakes(),
            EntryMistake::LoopKeyWithoutVariable(mistake),
        ))
    }
}

/// Reports a `#[default_impl]` on a generic provider impl, from the `E0207` on the impl's
/// parameter.
#[cgp_impl(new GenericDefaultImplStage)]
#[uses(HasReportedEntryMistakes, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(207) {
            return None;
        }
        let mistake = detect::detect_generic_default_impl(tcx?, Self::primary_span(diag)?)?;
        Some(report_entry_mistake(
            self.reported_entry_mistakes(),
            EntryMistake::GenericDefaultImpl(mistake),
        ))
    }
}

/// Reports a wiring entry whose key does not use its generic parameters, from the `E0207` on one.
#[cgp_impl(new EntryParametersStage)]
#[uses(HasReportedEntryMistakes, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(207) {
            return None;
        }
        let mistake = detect::detect_entry_parameters_not_in_key(tcx?, Self::primary_span(diag)?)?;
        Some(report_entry_mistake(
            self.reported_entry_mistakes(),
            EntryMistake::EntryParametersNotInKey(mistake),
        ))
    }
}

/// The claim on a mistake in a check table: its reshape, or a drop when `reported` holds it
/// already.
fn report_check_mistake(reported: &mut Vec<CheckMistake>, mistake: CheckMistake) -> Claim<Reshape> {
    report_once(reported, mistake, |mistake| {
        Reshape::new(ClassPlan::check_mistake(mistake), mistake.span_policy())
    })
}

/// The claim on a mistake in an entry's generic parameters: its reshape, or a drop when `reported`
/// holds it already. rustc's suggestions to remove the parameter or add it to the context are not
/// the fix, and the caret stays on the parameter alone.
fn report_entry_mistake(reported: &mut Vec<EntryMistake>, mistake: EntryMistake) -> Claim<Reshape> {
    report_once(reported, mistake, |mistake| {
        Reshape::new(ClassPlan::entry_mistake(mistake), SpanPolicy::Primary)
    })
}

/// The reshape of a mistake that `reported` does not hold yet, which it then does, or a
/// `Claim::Drop` for a repeat.
fn report_once<Mistake: PartialEq>(
    reported: &mut Vec<Mistake>,
    mistake: Mistake,
    reshape: impl FnOnce(&Mistake) -> Reshape,
) -> Claim<Reshape> {
    if reported.contains(&mistake) {
        return Claim::Drop;
    }
    let reshape = reshape(&mistake);
    reported.push(mistake);
    Claim::Take(reshape)
}
