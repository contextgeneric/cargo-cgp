//! The stages for the mistakes in an entry's generic parameters.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{
    ClassifyEntryParametersNotInKey, ClassifyGenericDefaultImpl, ClassifyLoopKeyWithoutVariable,
    EntryMistake, ReportEntryMistake,
};

/// Reports a `for` loop in a wiring whose key does not use its variable, from the `E0207` on it.
#[cgp_impl(new LoopKeyStage)]
#[uses(ReportEntryMistake, CanReadDiagnostic)]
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
            FactCx: ClassifyLoopKeyWithoutVariable
                        + HasSpanType<Span = Span>
                        + HasDefIdType<DefId = DefId>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(207) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let (entry, mistake) = self
            .fact_cx(handle?)
            .classify_loop_key_without_variable(caret)?;
        Some(self.report_entry_mistake(entry, EntryMistake::LoopKeyWithoutVariable(mistake)))
    }
}

/// Reports a `#[default_impl]` on a generic provider impl, from the `E0207` on the impl's
/// parameter.
#[cgp_impl(new GenericDefaultImplStage)]
#[uses(ReportEntryMistake, CanReadDiagnostic)]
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
            FactCx: ClassifyGenericDefaultImpl
                        + HasSpanType<Span = Span>
                        + HasDefIdType<DefId = DefId>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(207) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let (entry, mistake) = self.fact_cx(handle?).classify_generic_default_impl(caret)?;
        Some(self.report_entry_mistake(entry, EntryMistake::GenericDefaultImpl(mistake)))
    }
}

/// Reports a wiring entry whose key does not use its generic parameters, from the `E0207` on one.
#[cgp_impl(new EntryParametersStage)]
#[uses(ReportEntryMistake, CanReadDiagnostic)]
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
            FactCx: ClassifyEntryParametersNotInKey
                        + HasSpanType<Span = Span>
                        + HasDefIdType<DefId = DefId>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(207) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let (entry, mistake) = self
            .fact_cx(handle?)
            .classify_entry_parameters_not_in_key(caret)?;
        Some(self.report_entry_mistake(entry, EntryMistake::EntryParametersNotInKey(mistake)))
    }
}
