//! The stages for the mistakes in an entry's generic parameters, which share a memory of those
//! reported.

use cargo_cgp_error_processing::{Claim, ClassPlan, EntryMistake, SpanPolicy};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{
    CanReadDiagnostic, HasDiagnosticType, HasSpanType, Reshape, Stage, StageComponent,
};
use crate::emitter::stage::report_once::report_once;

/// The mistakes in entries' generic parameters already reported.
#[cgp_auto_getter]
pub trait HasReportedEntryMistakes {
    /// The mistakes, in the order reported.
    fn reported_entry_mistakes(&mut self) -> &mut Vec<EntryMistake>;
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

/// The claim on a mistake in an entry's generic parameters: its reshape, or a drop when `reported`
/// holds it already. rustc's suggestions to remove the parameter or add it to the context are not
/// the fix, and the caret stays on the parameter alone.
fn report_entry_mistake(reported: &mut Vec<EntryMistake>, mistake: EntryMistake) -> Claim<Reshape> {
    report_once(reported, mistake, |mistake| {
        Reshape::new(ClassPlan::entry_mistake(mistake), SpanPolicy::Primary)
    })
}
