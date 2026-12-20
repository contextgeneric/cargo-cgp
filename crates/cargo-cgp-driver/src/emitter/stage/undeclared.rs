//! The stages for a dependency a CGP body uses without declaring it: an undeclared trait, a
//! composite step called before its chain's earlier step, an inner provider used without
//! `#[use_provider]`, and a getter's owned return that is not `Copy`.

use cargo_cgp_error_processing::{
    ClassPlan, is_copy_bound_text, is_method_bounds_text, is_unbounded_type_param_item_text,
};
use rustc_errors::DiagInner;
use rustc_errors::codes::{E0277, E0599};
use rustc_middle::ty::TyCtxt;

use crate::detect;
use crate::emitter::edit::{diag_mentions, diagnostic_spans, main_message_text};
use crate::emitter::pipeline::{Reshape, SpanPolicy, Verdict};

/// Reword the vague `E0599` a trait called in a `#[cgp_fn]` or `#[cgp_impl]` body without
/// `#[uses(…)]` produces, since its method cannot resolve on the generated `__Context__`. The
/// reshape names the trait and carries the `#[uses(…)]` fix, keeping the caret on the call. Gated
/// to the two `E0599` shapes a method call and a `Self::method(…)` call produce: the method-bounds
/// message, or, for the second, whose main message is a Fluent one, its help.
/// [`detect::detect_undeclared_trait`] confirms it structurally. A call whose trait the impl
/// declares under its provider trait is dropped, since the `[CGP-E037]` on that bound states the
/// mistake.
pub fn undeclared_trait(tcx: Option<TyCtxt<'_>>, diag: &DiagInner) -> Verdict {
    if diag.code != Some(E0599)
        || !(main_message_text(diag).is_some_and(is_method_bounds_text)
            || diag_mentions(diag, is_unbounded_type_param_item_text))
    {
        return Verdict::Continue;
    }
    let (Some(tcx), Some(primary_span)) = (tcx, diag.span.primary_span()) else {
        return Verdict::Continue;
    };
    let spans = diagnostic_spans(diag);
    match detect::detect_undeclared_trait(tcx, primary_span, &spans) {
        Some(detect::UndeclaredCall::Trait(undeclared)) => Verdict::Reshape(Reshape::new(
            ClassPlan::undeclared_trait(&undeclared),
            SpanPolicy::Primary,
        )),
        Some(detect::UndeclaredCall::DeclaredAsProvider) => Verdict::Drop,
        None => Verdict::Continue,
    }
}

/// Reword the `E0599` of a `#[cgp_builder]` body that calls a builder step too early. The body runs
/// the step on an earlier step's output, as its `#[use_builder]` chain declares, before that
/// earlier step. rustc names only the type parameter that lacks the method. The reshape
/// `[CGP-E072]` names the earlier step and keeps the caret on the call. Like [`undeclared_trait`],
/// it is gated to the unbounded-type-parameter help that this `E0599` carries.
/// [`detect::detect_composite_step_out_of_order`] confirms it structurally.
pub fn composite_step_out_of_order(tcx: Option<TyCtxt<'_>>, diag: &DiagInner) -> Verdict {
    if diag.code != Some(E0599) || !diag_mentions(diag, is_unbounded_type_param_item_text) {
        return Verdict::Continue;
    }
    let (Some(tcx), Some(primary_span)) = (tcx, diag.span.primary_span()) else {
        return Verdict::Continue;
    };
    match detect::detect_composite_step_out_of_order(tcx, primary_span) {
        Some(out_of_order) => Verdict::Reshape(Reshape::new(
            ClassPlan::composite_step_out_of_order(&out_of_order),
            SpanPolicy::Primary,
        )),
        None => Verdict::Continue,
    }
}

/// Reword the `E0599` a higher-order provider produces when it calls an inner provider it never
/// imported with `#[use_provider]`, which leaks `__Context__` and suggests the wrong
/// (consumer-trait) bound. Gated to the "no associated item for a type parameter" shape, reported
/// during the calling body's typeck, where the detector's queries are cached (unlike the
/// resolution-class `E0599` emitted mid-`clauses_of`); its main message is a Fluent one, so its
/// help is read. [`detect::detect_missing_use_provider`] confirms it structurally.
pub fn missing_use_provider(tcx: Option<TyCtxt<'_>>, diag: &DiagInner) -> Verdict {
    if diag.code != Some(E0599) || !diag_mentions(diag, is_unbounded_type_param_item_text) {
        return Verdict::Continue;
    }
    let (Some(tcx), Some(primary_span)) = (tcx, diag.span.primary_span()) else {
        return Verdict::Continue;
    };
    match detect::detect_missing_use_provider(tcx, primary_span) {
        Some(missing) => Verdict::Reshape(Reshape::new(
            ClassPlan::missing_use_provider(&missing),
            SpanPolicy::Primary,
        )),
        None => Verdict::Continue,
    }
}

/// Reword the `E0277` a getter macro's `copy_value` call raises when a getter returns a field by
/// value whose type is not `Copy`. rustc names only the type, at the attribute, with a note on
/// `copy_value`'s bound. The reshape `[CGP-E071]` names the getter and keeps the caret. Gated to
/// an unmet `Copy` bound's message, so the detector walks the crate's bodies only for one.
/// [`detect::detect_getter_returns_non_copy`] confirms it structurally.
pub fn getter_returns_non_copy(tcx: Option<TyCtxt<'_>>, diag: &DiagInner) -> Verdict {
    if diag.code != Some(E0277) || !main_message_text(diag).is_some_and(is_copy_bound_text) {
        return Verdict::Continue;
    }
    let (Some(tcx), Some(primary_span)) = (tcx, diag.span.primary_span()) else {
        return Verdict::Continue;
    };
    match detect::detect_getter_returns_non_copy(tcx, primary_span) {
        Some(mistake) => Verdict::Reshape(Reshape::new(
            ClassPlan::getter_returns_non_copy(&mistake),
            SpanPolicy::Primary,
        )),
        None => Verdict::Continue,
    }
}
