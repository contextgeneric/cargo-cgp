//! The rustc-free model and wording for a provider-trait impl written without its macro.
//!
//! `#[cgp_provider]` (and `#[cgp_impl]`, which lowers to it) writes the provider's impl of the
//! provider trait together with the impl of `IsProviderFor` the provider trait requires as a
//! supertrait. An impl written by hand, without either macro, has no such marker impl, so the
//! compiler rejects it on its own supertrait bound, with a list of every unrelated implementor of
//! `IsProviderFor` beside it.
//!
//! [`ClassifyProviderImplWithoutMacro`](crate::ClassifyProviderImplWithoutMacro) recognizes the
//! shape, [`PlanProviderImplWithoutMacro`] words the coded header, and
//! [`HelpProviderImplWithoutMacro`] gives the fix.

use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::PROVIDER_IMPL_WITHOUT_MACRO;

/// A provider-trait impl on a provider struct that has no `IsProviderFor` impl for the trait's
/// component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderImplWithoutMacro {
    /// The provider struct the impl is written for, e.g. `GreetHello`.
    pub provider: String,
    /// The provider trait the impl implements, e.g. `Greeter`.
    pub provider_trait: String,
}

/// Plans a provider-trait impl written without `#[cgp_provider]` (`[CGP-E039]`).
#[cgp_impl(new PlanProviderImplWithoutMacro)]
#[default_impl(ProviderImplWithoutMacro in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<ProviderImplWithoutMacro> {
    fn plan_class(&self, mistake: &ProviderImplWithoutMacro) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{PROVIDER_IMPL_WITHOUT_MACRO}] the impl of `{}` for `{}` is written without `#[cgp_provider]`",
                mistake.provider_trait, mistake.provider,
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &ProviderImplWithoutMacro) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a provider-trait impl written without its macro: the macro that writes the marker
/// impl with the provider impl.
#[cgp_impl(new HelpProviderImplWithoutMacro)]
#[default_impl(ProviderImplWithoutMacro in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<ProviderImplWithoutMacro> {
    fn class_helps(&self, mistake: &ProviderImplWithoutMacro) -> Vec<String> {
        vec![format!(
            "add `#[cgp_provider]` to the impl of `{}`, or write the provider with `#[cgp_impl]`",
            mistake.provider_trait,
        )]
    }
}
