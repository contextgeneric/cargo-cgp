//! The stages for a mistake in a body that `#[handle_error]` or `#[handle_log]` rewrites
//! (`[CGP-E080]` to `[CGP-E083]`).
//!
//! Each rewords the error of a mistake that a magic method or macro fixes, keeping the caret. A
//! stage is gated by the error's code and message, and its detector confirms the mistake
//! structurally, so a hand-written impl keeps rustc's error. The stages run before the `?`
//! cascade's, so a `?` in such a body is reworded rather than dropped.

use cargo_cgp_error_processing::{
    BodyMistake, Claim, ClassPlan, SpanPolicy, is_log_value_bound_text,
    is_question_mark_conversion_text, is_untyped_raise_bound_text,
};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{
    CanReadDiagnostic, HasDiagnosticType, HasReshapeType, HasSpanType, Stage, StageComponent,
};

/// Reports a `.wrap_error()` on a foreign error (`[CGP-E082]`).
#[cgp_impl(new WrapForeignErrorStage)]
#[uses(CanReadDiagnostic, RewordBodyMistake)]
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
        Some(Self::reword_body_mistake(BodyMistake::WrapForeignError(
            mistake,
        )))
    }
}

/// Reports a `?` on a foreign error (`[CGP-E080]`).
#[cgp_impl(new QuestionMarkOnForeignErrorStage)]
#[uses(CanReadDiagnostic, RewordBodyMistake)]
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
        Some(Self::reword_body_mistake(
            BodyMistake::QuestionMarkOnForeignError(mistake),
        ))
    }
}

/// Reports an untyped `.raise_error()` whose source nothing declares (`[CGP-E081]`).
#[cgp_impl(new UntypedRaiseStage)]
#[uses(CanReadDiagnostic, RewordBodyMistake)]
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
        Some(Self::reword_body_mistake(BodyMistake::UntypedRaise(
            mistake,
        )))
    }
}

/// Reports a log field that is not a `LogValue` (`[CGP-E083]`).
#[cgp_impl(new LogFieldNotLogValueStage)]
#[uses(CanReadDiagnostic, RewordBodyMistake)]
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
        Some(Self::reword_body_mistake(BodyMistake::LogFieldNotLogValue(
            mistake,
        )))
    }
}

/// The claim that rewords `mistake`.
#[cgp_fn]
#[use_type(HasReshapeType.Reshape)]
pub fn reword_body_mistake(mistake: BodyMistake) -> Claim<Reshape> {
    Claim::Take(Self::new_reshape(
        ClassPlan::body_mistake(&mistake),
        SpanPolicy::Primary,
    ))
}
