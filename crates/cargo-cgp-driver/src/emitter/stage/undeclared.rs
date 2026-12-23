//! The stages for a dependency a CGP body uses without declaring it: an undeclared trait, a
//! composite step called before its chain's earlier step, an inner provider used without
//! `#[use_provider]`, and a getter's owned return that is not `Copy`.

use cargo_cgp_error_processing::{
    Claim, ClassPlan, SpanPolicy, is_copy_bound_text, is_method_bounds_text,
    is_unbounded_type_param_item_text,
};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{
    CanReadDiagnostic, CanReadSpans, CanSearchMessages, HasDiagnosticType, HasSpanType, Reshape,
    Stage, StageComponent,
};

/// Rewords the vague `E0599` a trait called in a `#[cgp_fn]` or `#[cgp_impl]` body without
/// `#[uses(…)]` produces, since its method cannot resolve on the generated `__Context__`. The
/// reshape names the trait and carries the `#[uses(…)]` fix, keeping the caret on the call. Gated
/// to the two `E0599` shapes a method call and a `Self::method(…)` call produce: the method-bounds
/// message, or, for the second, whose main message is a Fluent one, its help.
/// [`detect::detect_undeclared_trait`] confirms it structurally. A call whose trait the impl
/// declares under its provider trait is dropped, since the `[CGP-E037]` on that bound states the
/// mistake.
#[cgp_impl(new UndeclaredTraitStage)]
#[uses(CanReadDiagnostic, CanSearchMessages, CanReadSpans)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(599)
            || !(Self::main_message(diag).is_some_and(is_method_bounds_text)
                || Self::has_text(diag, is_unbounded_type_param_item_text))
        {
            return None;
        }
        let spans = Self::all_spans(diag);
        let claim = detect::detect_undeclared_trait(tcx?, Self::primary_span(diag)?, &spans)?;
        Some(claim.map(|undeclared| {
            Reshape::new(
                ClassPlan::undeclared_trait(&undeclared),
                SpanPolicy::Primary,
            )
        }))
    }
}

/// Rewords the `E0599` of a `#[cgp_builder]` body that calls a builder step too early. The body
/// runs the step on an earlier step's output, as its `#[use_builder]` chain declares, before that
/// earlier step. rustc names only the type parameter that lacks the method. The reshape
/// `[CGP-E072]` names the earlier step and keeps the caret on the call. Like
/// [`UndeclaredTraitStage`], it is gated to the unbounded-type-parameter help that this `E0599`
/// carries. [`detect::detect_composite_step_out_of_order`] confirms it structurally.
#[cgp_impl(new CompositeStepOutOfOrderStage)]
#[uses(CanReadDiagnostic, CanSearchMessages)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(599) || !Self::has_text(diag, is_unbounded_type_param_item_text)
        {
            return None;
        }
        let out_of_order =
            detect::detect_composite_step_out_of_order(tcx?, Self::primary_span(diag)?)?;
        Some(Claim::Take(Reshape::new(
            ClassPlan::composite_step_out_of_order(&out_of_order),
            SpanPolicy::Primary,
        )))
    }
}

/// Rewords the `E0599` a higher-order provider produces when it calls an inner provider it never
/// imported with `#[use_provider]`, which leaks `__Context__` and suggests the wrong
/// (consumer-trait) bound. Gated to the "no associated item for a type parameter" shape, reported
/// during the calling body's typeck, where the detector's queries are cached (unlike the
/// resolution-class `E0599` emitted mid-`clauses_of`); its main message is a Fluent one, so its
/// help is read. [`detect::detect_missing_use_provider`] confirms it structurally.
#[cgp_impl(new MissingUseProviderStage)]
#[uses(CanReadDiagnostic, CanSearchMessages)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(599) || !Self::has_text(diag, is_unbounded_type_param_item_text)
        {
            return None;
        }
        let missing = detect::detect_missing_use_provider(tcx?, Self::primary_span(diag)?)?;
        Some(Claim::Take(Reshape::new(
            ClassPlan::missing_use_provider(&missing),
            SpanPolicy::Primary,
        )))
    }
}

/// Rewords the `E0277` of a getter macro's `copy_value` call on a getter's owned return. The
/// return's type is not `Copy`. rustc names only the type, at the attribute, with a note on
/// `copy_value`'s bound. The reshape `[CGP-E071]` names the getter and keeps the caret. Gated to
/// an unmet `Copy` bound's message, so the detector walks the crate's bodies only for one.
/// [`detect::detect_getter_returns_non_copy`] confirms it structurally.
#[cgp_impl(new GetterReturnsNonCopyStage)]
#[uses(CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277)
            || !Self::main_message(diag).is_some_and(is_copy_bound_text)
        {
            return None;
        }
        let mistake = detect::detect_getter_returns_non_copy(tcx?, Self::primary_span(diag)?)?;
        Some(Claim::Take(Reshape::new(
            ClassPlan::getter_returns_non_copy(&mistake),
            SpanPolicy::Primary,
        )))
    }
}
