//! The stages for a provider-trait impl written without `#[cgp_provider]`, and the failure it
//! leaves behind.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_item_names::IS_PROVIDER_FOR_TRAIT;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_trait_misuse::ProviderImplWithoutMacro;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{
    CanReadDiagnostic, HasDiagnosticType, HasReshapeType, ReshapeOf, Stage, StageComponent,
};

/// The provider structs reported as written without `#[cgp_provider]`, so a later failure on one is
/// that report's consequence.
#[cgp_auto_getter]
pub trait HasMacrolessProviders {
    /// The provider structs, by name, each once.
    fn macroless_providers(&mut self) -> &mut Vec<String>;
}

/// Rewords the `E0277` a provider-trait impl without `#[cgp_provider]` produces. rustc rejects it
/// on the provider trait's `IsProviderFor` supertrait and lists every unrelated implementor beside
/// it; the reshape names the provider, carries the macro in a help, and keeps the caret on the
/// impl.
///
/// The stage collects the provider before any diagnostic is transformed, so
/// [`DropMacrolessConsequence`] drops a check that restates the mistake even when the check arrived
/// first.
#[cgp_impl(new ReportMacrolessProvider)]
#[uses(HasMacrolessProviders, DetectMacrolessProvider, CanPlanClass<ProviderImplWithoutMacro>)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn collect_stage(&mut self, tcx: Option<TyCtxt<'tcx>>, diag: &Diagnostic) {
        if let Some(mistake) = Self::detect_macroless_provider(tcx, diag) {
            remember(self.macroless_providers(), mistake.provider);
        }
    }

    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        let mistake = Self::detect_macroless_provider(tcx, diag)?;
        let reshape = self.reshape_of(&mistake);
        remember(self.macroless_providers(), mistake.provider);
        Some(Claim::Take(reshape))
    }
}

/// Drops a check or call that fails on the `IsProviderFor` bound of a provider reported or
/// collected, since it restates that one mistake.
#[cgp_impl(new DropMacrolessConsequence)]
#[uses(HasMacrolessProviders, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn run_stage(&mut self, _handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277) {
            return None;
        }
        let text = Self::main_message(diag)?;
        self.macroless_providers()
            .iter()
            .any(|provider| text.contains(&format!("`{provider}: {IS_PROVIDER_FOR_TRAIT}<")))
            .then_some(Claim::Drop)
    }
}

/// The provider-trait impl written without `#[cgp_provider]` that `diag` reports: an `E0277` whose
/// message names `IsProviderFor`, confirmed structurally by
/// [`detect::detect_provider_impl_without_macro`].
#[cgp_fn]
#[uses(CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
pub fn detect_macroless_provider(
    tcx: Option<TyCtxt<'_>>,
    diag: &Diagnostic,
) -> Option<ProviderImplWithoutMacro> {
    if Self::code(diag) != Some(277)
        || !Self::main_message(diag).is_some_and(|text| text.contains(IS_PROVIDER_FOR_TRAIT))
    {
        return None;
    }
    detect::detect_provider_impl_without_macro(tcx?, Self::primary_span(diag)?)
}

/// Record `provider` as reported, once.
fn remember(providers: &mut Vec<String>, provider: String) {
    if !providers.contains(&provider) {
        providers.push(provider);
    }
}
