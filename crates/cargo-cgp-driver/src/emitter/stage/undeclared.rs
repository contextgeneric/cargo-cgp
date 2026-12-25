//! The stages for a dependency a CGP body uses without declaring it: an undeclared trait, and an
//! inner provider used without `#[use_provider]`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_signals::{is_method_bounds_text, is_unbounded_type_param_item_text};
use cargo_cgp_stage::{
    CanReadDiagnostic, CanReadSpans, CanSearchMessages, HasDiagnosticType, HasFactCx,
    HasReshapeType, ReshapeOf, Stage, StageComponent,
};
use cargo_cgp_undeclared_traits::{MissingUseProvider, UndeclaredTrait};
use cgp::prelude::*;

use crate::detect::{ClassifyMissingUseProvider, ClassifyUndeclaredTrait};

/// Rewords the vague `E0599` a trait called in a `#[cgp_fn]` or `#[cgp_impl]` body without
/// `#[uses(…)]` produces, since its method cannot resolve on the generated `__Context__`. The
/// reshape names the trait and carries the `#[uses(…)]` fix, keeping the caret on the call. Gated
/// to the two `E0599` shapes a method call and a `Self::method(…)` call produce: the method-bounds
/// message, or, for the second, whose main message is a Fluent one, its help.
/// [`ClassifyUndeclaredTrait`] confirms it structurally. A call whose trait the impl declares under
/// its provider trait is dropped, since the `[CGP-E037]` on that bound states the mistake.
#[cgp_impl(new UndeclaredTraitStage)]
#[uses(CanReadDiagnostic, CanSearchMessages, CanReadSpans, CanPlanClass<UndeclaredTrait>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyUndeclaredTrait + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(599)
            || !(Self::main_message(diag).is_some_and(is_method_bounds_text)
                || Self::has_text(diag, is_unbounded_type_param_item_text))
        {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let spans = Self::all_spans(diag);
        let claim = self
            .fact_cx(handle?)
            .classify_undeclared_trait(caret, &spans)?;
        Some(claim.map(|undeclared| self.reshape_of(&undeclared)))
    }
}

/// Rewords the `E0599` a higher-order provider produces when it calls an inner provider it never
/// imported with `#[use_provider]`, which leaks `__Context__` and suggests the wrong
/// (consumer-trait) bound. Gated to the "no associated item for a type parameter" shape, reported
/// during the calling body's typeck, where the queries of the facts are cached (unlike the
/// resolution-class `E0599` emitted mid-`clauses_of`); its main message is a Fluent one, so its
/// help is read. [`ClassifyMissingUseProvider`] confirms it structurally.
#[cgp_impl(new MissingUseProviderStage)]
#[uses(CanReadDiagnostic, CanSearchMessages, CanPlanClass<MissingUseProvider>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyMissingUseProvider + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(599) || !Self::has_text(diag, is_unbounded_type_param_item_text)
        {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let missing = self.fact_cx(handle?).classify_missing_use_provider(caret)?;
        Some(Claim::Take(self.reshape_of(&missing)))
    }
}
