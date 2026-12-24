//! The stages for a mistake in a body that `#[handle_error]` or `#[handle_log]` rewrites
//! (`[CGP-E080]` to `[CGP-E083]`).
//!
//! Each rewords the error of a mistake that a magic method or macro fixes, keeping the caret. A
//! stage is gated by the error's code and message, and its detector confirms the mistake
//! structurally, so a hand-written impl keeps rustc's error. The stages run before the `?`
//! cascade's, so a `?` in such a body is reworded rather than dropped.

use cargo_cgp_body_mistakes::{
    LogFieldNotLogValue, QuestionMarkOnForeignError, UntypedRaise, WrapForeignError,
    is_log_value_bound_text, is_question_mark_conversion_text, is_untyped_raise_bound_text,
};
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{
    CanReadDiagnostic, HasDiagnosticType, HasReshapeType, ReshapeOf, Stage, StageComponent,
};

/// Reports a `.wrap_error()` on a foreign error (`[CGP-E082]`).
#[cgp_impl(new WrapForeignErrorStage)]
#[uses(CanReadDiagnostic, CanPlanClass<WrapForeignError>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(308) {
            return None;
        }
        let mistake = detect::detect_wrap_foreign_error(tcx?, Self::primary_span(diag)?)?;
        Some(Claim::Take(self.reshape_of(&mistake)))
    }
}

/// Reports a `?` on a foreign error (`[CGP-E080]`).
#[cgp_impl(new QuestionMarkOnForeignErrorStage)]
#[uses(CanReadDiagnostic, CanPlanClass<QuestionMarkOnForeignError>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277)
            || !Self::main_message(diag).is_some_and(is_question_mark_conversion_text)
        {
            return None;
        }
        let mistake =
            detect::detect_question_mark_on_foreign_error(tcx?, Self::primary_span(diag)?)?;
        Some(Claim::Take(self.reshape_of(&mistake)))
    }
}

/// Reports an untyped `.raise_error()` whose source nothing declares (`[CGP-E081]`).
#[cgp_impl(new UntypedRaiseStage)]
#[uses(CanReadDiagnostic, CanPlanClass<UntypedRaise>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277)
            || !Self::main_message(diag).is_some_and(is_untyped_raise_bound_text)
        {
            return None;
        }
        let mistake = detect::detect_untyped_raise(tcx?, Self::primary_span(diag)?)?;
        Some(Claim::Take(self.reshape_of(&mistake)))
    }
}

/// Reports a log field that is not a `LogValue` (`[CGP-E083]`).
#[cgp_impl(new LogFieldNotLogValueStage)]
#[uses(CanReadDiagnostic, CanPlanClass<LogFieldNotLogValue>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277)
            || !Self::main_message(diag).is_some_and(is_log_value_bound_text)
        {
            return None;
        }
        let mistake = detect::detect_log_field_not_log_value(tcx?, Self::primary_span(diag)?)?;
        Some(Claim::Take(self.reshape_of(&mistake)))
    }
}
