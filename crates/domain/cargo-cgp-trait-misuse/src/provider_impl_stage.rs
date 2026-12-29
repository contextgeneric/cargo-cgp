//! The stages for a provider-trait impl written without `#[cgp_provider]`, and the failure it
//! leaves behind.

use cargo_cgp_bound_text::is_instance_of_bound;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_item_names::IS_PROVIDER_FOR_TRAIT;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_signals::{required_trait_name, unmet_bound_in_text};
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeClass, Stage,
    StageComponent,
};
use cgp::prelude::*;

use crate::{ClassifyProviderImplWithoutMacro, DetectedMacrolessImpl, ProviderImplWithoutMacro};

/// The `IsProviderFor` impl that a provider-trait impl lacks, without `#[cgp_provider]` or with one
/// that writes it for another key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingMarkerImpl {
    /// What it would implement, as the compiler writes it in the error on the provider-trait impl:
    /// `ShowAs<T>: IsProviderFor<ShowerComponent, C, T>`.
    pub bound: String,
    /// The names of the impl's own parameters, such as `T` and `C`.
    pub params: Vec<String>,
}

/// The impls reported as written without `#[cgp_provider]`, or with a macro that took another key,
/// so a later failure that the right macro prevents is that report's consequence.
#[cgp_auto_getter]
pub trait HasMissingMarkerImpls {
    /// What each of the impls lacks, each once.
    fn missing_marker_impls(&mut self) -> &mut Vec<MissingMarkerImpl>;
}

/// Rewords the `E0277` a provider-trait impl without `#[cgp_provider]` produces. rustc rejects it
/// on the provider trait's `IsProviderFor` supertrait and lists every unrelated implementor beside
/// it; the reshape names the provider, carries the macro in a help, and keeps the caret on the
/// impl.
///
/// The stage collects the impl before any diagnostic is transformed, so a check that restates the
/// mistake is known ([`FollowsFromMissingMacro`]) even when the check arrived first.
#[cgp_impl(new ReportMacrolessProvider)]
#[uses(
    HasMissingMarkerImpls,
    DetectMacrolessProvider<Handle>,
    CanHelpClass<ProviderImplWithoutMacro>,
    CanPlanClass<ProviderImplWithoutMacro>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn collect_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) {
        if let Some((_, missing)) = self.detect_macroless_provider(handle, diag) {
            remember_missing_marker(self.missing_marker_impls(), missing);
        }
    }

    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        let (mistake, missing) = self.detect_macroless_provider(handle, diag)?;
        let reshape = self.reshape_class(&mistake);
        remember_missing_marker(self.missing_marker_impls(), missing);
        Some(Claim::Take(reshape))
    }
}

/// Whether the error message `text` is about an `IsProviderFor` bound that the macro, with the
/// right key, would make hold on an impl reported or collected. A bound of the same provider for
/// another component, another context, or other arguments than the impl's is none.
///
/// The failure restates that one mistake, unless a need of the provider fails as well, which is a
/// mistake of its own. The bound does not tell, so ask only once the search for such a cause has
/// found none.
#[cgp_fn]
pub fn follows_from_missing_macro(
    &self,
    #[implicit] missing_marker_impls: &[MissingMarkerImpl],
    text: &str,
) -> bool {
    unmet_bound_in_text(text).is_some_and(|unmet| {
        missing_marker_impls
            .iter()
            .any(|missing| is_instance_of_bound(unmet, &missing.bound, &missing.params))
    })
}

/// The provider-trait impl written without `#[cgp_provider]` that `diag` reports: an `E0277` on
/// a bound of `IsProviderFor`, confirmed structurally by [`ClassifyProviderImplWithoutMacro`].
/// The second value is what the message says that the impl lacks.
#[cgp_fn]
#[uses(CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span)]
pub fn detect_macroless_provider<Handle>(
    &self,
    handle: Option<Handle>,
    diag: &Diagnostic,
) -> Option<(ProviderImplWithoutMacro, MissingMarkerImpl)>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyProviderImplWithoutMacro + HasSpanType<Span = Span>,
        >,
{
    if Self::code(diag) != Some(277) {
        return None;
    }
    let bound = unmet_bound_in_text(Self::main_message(diag)?)?;
    if required_trait_name(bound) != Some(IS_PROVIDER_FOR_TRAIT) {
        return None;
    }
    let caret = Self::primary_span(diag)?;
    let DetectedMacrolessImpl { mistake, params } = self
        .fact_cx(handle?)
        .classify_provider_impl_without_macro(caret)?;
    let bound = bound.to_owned();
    Some((mistake, MissingMarkerImpl { bound, params }))
}

/// Record `missing` as reported, once.
pub fn remember_missing_marker(reported: &mut Vec<MissingMarkerImpl>, missing: MissingMarkerImpl) {
    if !reported.contains(&missing) {
        reported.push(missing);
    }
}
