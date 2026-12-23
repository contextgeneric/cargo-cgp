//! The stage for a mistake in a body that `#[handle_error]` or `#[handle_log]` rewrites
//! (`[CGP-E080]` to `[CGP-E083]`).

use cargo_cgp_error_processing::{
    BodyMistake, Claim, ClassPlan, SpanPolicy, is_log_value_bound_text,
    is_question_mark_conversion_text, is_untyped_raise_bound_text,
};
use rustc_errors::DiagInner;
use rustc_errors::codes::{E0277, E0308};
use rustc_middle::ty::TyCtxt;

use crate::detect;
use crate::emitter::edit::main_message_text;
use crate::emitter::pipeline::Reshape;

/// Reword the error of a body mistake that a magic method or macro fixes, keeping the caret: a `?`
/// on a foreign error (`[CGP-E080]`), an untyped `.raise_error()` whose source nothing declares
/// (`[CGP-E081]`), `.wrap_error()` on a foreign error (`[CGP-E082]`), and a log field that is not a
/// `LogValue` (`[CGP-E083]`). Each signal is gated by its code and message. Its detector then
/// confirms it structurally, so a hand-written impl keeps rustc's error. The stage runs before the
/// `?` cascade stage, so a `?` in such a body is reworded rather than dropped.
pub fn magic_body(tcx: Option<TyCtxt<'_>>, diag: &DiagInner) -> Option<Claim<Reshape>> {
    let (tcx, primary_span) = (tcx?, diag.span.primary_span()?);
    let message = main_message_text(diag);
    let mistake = if diag.code == Some(E0308) {
        detect::detect_wrap_foreign_error(tcx, primary_span).map(BodyMistake::WrapForeignError)
    } else if diag.code != Some(E0277) {
        None
    } else if message.is_some_and(is_question_mark_conversion_text) {
        detect::detect_question_mark_on_foreign_error(tcx, primary_span)
            .map(BodyMistake::QuestionMarkOnForeignError)
    } else if message.is_some_and(is_untyped_raise_bound_text) {
        detect::detect_untyped_raise(tcx, primary_span).map(BodyMistake::UntypedRaise)
    } else if message.is_some_and(is_log_value_bound_text) {
        detect::detect_log_field_not_log_value(tcx, primary_span)
            .map(BodyMistake::LogFieldNotLogValue)
    } else {
        None
    }?;
    Some(Claim::Take(Reshape::new(
        ClassPlan::body_mistake(&mistake),
        SpanPolicy::Primary,
    )))
}
