//! The stages for a mistake in a body that `#[handle_error]` or `#[handle_log]` rewrites
//! (`[CGP-E080]` to `[CGP-E083]`).
//!
//! Each rewords the error of a mistake that a magic method or macro fixes, keeping the caret. A
//! stage is gated by the error's code and message, and its decision confirms the mistake
//! structurally, so a hand-written impl keeps rustc's error. The `?` errors that the flush can drop
//! have other messages than these, so it never drops a `?` on a foreign error.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeClass, Stage,
    StageComponent,
};
use cgp::prelude::*;

use crate::{
    ClassifyLogFieldNotLogValue, ClassifyQuestionMarkOnForeignError, ClassifyUntypedRaise,
    ClassifyWrapForeignError, LogFieldNotLogValue, QuestionMarkOnForeignError, UntypedRaise,
    WrapForeignError, is_question_mark_conversion_text, is_untyped_raise_bound_text,
    unlogged_type_in_text,
};

/// Reports a `.wrap_error()` on a foreign error (`[CGP-E082]`).
#[cgp_impl(new WrapForeignErrorStage)]
#[uses(CanReadDiagnostic, CanHelpClass<WrapForeignError>, CanPlanClass<WrapForeignError>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self:
        for<'a> HasFactCx<'a, Handle, FactCx: ClassifyWrapForeignError + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(308) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let mistake = self.fact_cx(handle?).classify_wrap_foreign_error(caret)?;
        Some(Claim::Take(self.reshape_class(&mistake)))
    }
}

/// Reports a `?` on a foreign error (`[CGP-E080]`).
#[cgp_impl(new QuestionMarkOnForeignErrorStage)]
#[uses(
    CanReadDiagnostic,
    CanHelpClass<QuestionMarkOnForeignError>,
    CanPlanClass<QuestionMarkOnForeignError>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyQuestionMarkOnForeignError + HasSpanType<Span = Span>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277)
            || !Self::main_message(diag).is_some_and(is_question_mark_conversion_text)
        {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let mistake = self
            .fact_cx(handle?)
            .classify_question_mark_on_foreign_error(caret)?;
        Some(Claim::Take(self.reshape_class(&mistake)))
    }
}

/// Reports an untyped `.raise_error()` whose source nothing declares (`[CGP-E081]`).
#[cgp_impl(new UntypedRaiseStage)]
#[uses(CanReadDiagnostic, CanHelpClass<UntypedRaise>, CanPlanClass<UntypedRaise>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyUntypedRaise + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277)
            || !Self::main_message(diag).is_some_and(is_untyped_raise_bound_text)
        {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let mistake = self.fact_cx(handle?).classify_untyped_raise(caret)?;
        Some(Claim::Take(self.reshape_class(&mistake)))
    }
}

/// Reports the log fields of a type that is not a `LogValue` (`[CGP-E083]`).
#[cgp_impl(new LogFieldNotLogValueStage)]
#[uses(CanReadDiagnostic, CanHelpClass<LogFieldNotLogValue>, CanPlanClass<LogFieldNotLogValue>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyLogFieldNotLogValue + HasSpanType<Span = Span>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277) {
            return None;
        }
        let reported = Self::main_message(diag).and_then(unlogged_type_in_text)?;
        let caret = Self::primary_span(diag)?;
        let mistake = self
            .fact_cx(handle?)
            .classify_log_field_not_log_value(caret, reported)?;
        Some(Claim::Take(self.reshape_class(&mistake)))
    }
}
