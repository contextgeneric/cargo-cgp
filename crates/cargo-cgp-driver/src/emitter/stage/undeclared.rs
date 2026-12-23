//! The stages for a dependency a CGP body uses without declaring it: an undeclared trait, and an
//! inner provider used without `#[use_provider]`.

use cargo_cgp_error_processing::{
    Claim, ClassPlan, SpanPolicy, is_method_bounds_text, is_unbounded_type_param_item_text,
};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{
    CanReadDiagnostic, CanReadSpans, CanSearchMessages, HasDiagnosticType, HasReshapeType,
    HasSpanType, Stage, StageComponent,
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
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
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
            Self::new_reshape(
                ClassPlan::undeclared_trait(&undeclared),
                SpanPolicy::Primary,
            )
        }))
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
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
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
        Some(Claim::Take(Self::new_reshape(
            ClassPlan::missing_use_provider(&missing),
            SpanPolicy::Primary,
        )))
    }
}
