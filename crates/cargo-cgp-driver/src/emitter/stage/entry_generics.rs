//! The stages for the mistakes in an entry's generic parameters, which share a memory of those
//! reported.

use cargo_cgp_claim::Claim;
use cargo_cgp_entry_generics::EntryMistake;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeOf, Stage,
    StageComponent, report_once,
};
use cgp::prelude::*;

use crate::detect::{
    ClassifyEntryParametersNotInKey, ClassifyGenericDefaultImpl, ClassifyLoopKeyWithoutVariable,
};

/// The mistakes in entries' generic parameters already reported.
#[cgp_auto_getter]
pub trait HasReportedEntryMistakes {
    /// The mistakes, in the order reported.
    fn reported_entry_mistakes(&mut self) -> &mut Vec<EntryMistake>;
}

/// Reports a `for` loop in a wiring whose key does not use its variable, from the `E0207` on it.
#[cgp_impl(new LoopKeyStage)]
#[uses(ReportEntryMistake, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyLoopKeyWithoutVariable + HasSpanType<Span = Span>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(207) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let mistake = self
            .fact_cx(handle?)
            .classify_loop_key_without_variable(caret)?;
        Some(self.report_entry_mistake(EntryMistake::LoopKeyWithoutVariable(mistake)))
    }
}

/// Reports a `#[default_impl]` on a generic provider impl, from the `E0207` on the impl's
/// parameter.
#[cgp_impl(new GenericDefaultImplStage)]
#[uses(ReportEntryMistake, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyGenericDefaultImpl + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(207) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let mistake = self.fact_cx(handle?).classify_generic_default_impl(caret)?;
        Some(self.report_entry_mistake(EntryMistake::GenericDefaultImpl(mistake)))
    }
}

/// Reports a wiring entry whose key does not use its generic parameters, from the `E0207` on one.
#[cgp_impl(new EntryParametersStage)]
#[uses(ReportEntryMistake, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyEntryParametersNotInKey + HasSpanType<Span = Span>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(207) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let mistake = self
            .fact_cx(handle?)
            .classify_entry_parameters_not_in_key(caret)?;
        Some(self.report_entry_mistake(EntryMistake::EntryParametersNotInKey(mistake)))
    }
}

/// The claim on a mistake in an entry's generic parameters: its reshape, or a drop when the context
/// holds it as reported already. rustc's suggestions to remove the parameter or add it to the
/// context are not the fix, and the caret stays on the parameter alone.
#[cgp_fn]
#[uses(HasReportedEntryMistakes, CanPlanClass<EntryMistake>)]
#[use_type(HasReshapeType.Reshape)]
pub fn report_entry_mistake(&mut self, mistake: EntryMistake) -> Claim<Reshape> {
    let reshape = self.reshape_of(&mistake);
    report_once(self.reported_entry_mistakes(), mistake, reshape)
}
