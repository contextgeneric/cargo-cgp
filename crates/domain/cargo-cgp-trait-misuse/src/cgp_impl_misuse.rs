//! The rustc-free model and wording for a `#[cgp_impl]` that names the wrong trait: a consumer
//! trait in its header or in an inner-provider bound, or a header trait that is no CGP component.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/trait-misuse.md` and the `CGP-E032`
//! to `CGP-E034` entries of `cgp-knowledge-base/cargo-cgp/error-code.md`.

use cargo_cgp_phrase::with_arguments;
use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::{
    CONSUMER_TRAIT_IN_PROVIDER_BOUND, CONSUMER_TRAIT_IN_PROVIDER_IMPL, NON_CGP_TRAIT_IN_CGP_IMPL,
};

/// A trait named where a `#[cgp_impl]` provider trait belongs: in the impl header, or in a
/// higher-order provider's inner-provider bound.
///
/// Each mistake's header replaces the raw `E0107`, naming the trait the programmer wrote instead of
/// the generated `__Context__` scaffolding the raw errors talk about, and its help states the fix
/// the raw errors never do. A trait the fix names carries the arguments the program wrote, so the
/// reader can type it as it stands.
#[derive(Debug, Clone, PartialEq, Eq, CgpData)]
pub enum CgpImplMisuse {
    /// `[CGP-E032]`: the impl header names the component's consumer trait.
    ConsumerTraitInProviderImpl(ConsumerTraitInProviderImpl),
    /// `[CGP-E033]`: the impl header names a trait that is not a CGP component.
    NonCgpTraitInCgpImpl(NonCgpTraitInCgpImpl),
    /// `[CGP-E034]`: an inner-provider bound names the component's consumer trait.
    ConsumerTraitInProviderBound(ConsumerTraitInProviderBound),
}

/// The impl header names the component's *consumer* trait; `provider` is the provider trait to
/// use instead (recovered from the consumer↔provider fingerprint).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerTraitInProviderImpl {
    /// The consumer trait the header names.
    pub consumer: String,
    /// The provider trait the header should name.
    pub provider: String,
    /// The generic arguments the header gives the consumer trait, as written, without the
    /// context the macro inserts; empty for a component without parameters.
    pub arguments: Vec<String>,
}

/// The impl header names a trait that is not a CGP component, so there is no provider trait to
/// suggest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonCgpTraitInCgpImpl {
    /// The trait the header names.
    pub trait_name: String,
}

/// An inner-provider bound (typically written through `#[use_provider]`) names the component's
/// *consumer* trait where its *provider* trait belongs; `provider` is the provider trait to
/// use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerTraitInProviderBound {
    /// The consumer trait the bound names.
    pub consumer: String,
    /// The provider trait the bound should name.
    pub provider: String,
    /// The generic arguments the bound gives the consumer trait, as written, without the
    /// context the attribute inserts; empty for a component without parameters.
    pub arguments: Vec<String>,
}

/// Plans a `#[cgp_impl]` header that names a consumer trait (`[CGP-E032]`).
#[cgp_impl(new PlanConsumerTraitInProviderImpl)]
#[default_impl(ConsumerTraitInProviderImpl in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<ConsumerTraitInProviderImpl> {
    fn plan_class(&self, misuse: &ConsumerTraitInProviderImpl) -> ClassPlan {
        let ConsumerTraitInProviderImpl {
            consumer, provider, ..
        } = misuse;
        ClassPlan {
            header: format!(
                "[{CONSUMER_TRAIT_IN_PROVIDER_IMPL}] `{consumer}` is a consumer trait, but a \
                 `#[cgp_impl]` provider must implement its provider trait `{provider}`",
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &ConsumerTraitInProviderImpl) -> SpanPolicy {
        // rustc's caret is already on the misused trait's name, and its "expected N generic
        // arguments" label does not fit the header.
        SpanPolicy::Primary
    }
}

/// Helps with a `#[cgp_impl]` header that names a consumer trait: the provider trait to target.
#[cgp_impl(new HelpConsumerTraitInProviderImpl)]
#[default_impl(ConsumerTraitInProviderImpl in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<ConsumerTraitInProviderImpl> {
    fn class_helps(&self, misuse: &ConsumerTraitInProviderImpl) -> Vec<String> {
        let ConsumerTraitInProviderImpl {
            consumer,
            provider,
            arguments,
        } = misuse;
        vec![format!(
            "change the impl header to target the provider trait: `impl {}` (not `impl {}`)",
            with_arguments(provider, arguments),
            with_arguments(consumer, arguments),
        )]
    }
}

/// Plans a `#[cgp_impl]` header that names a trait of no component (`[CGP-E033]`).
#[cgp_impl(new PlanNonCgpTraitInCgpImpl)]
#[default_impl(NonCgpTraitInCgpImpl in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<NonCgpTraitInCgpImpl> {
    fn plan_class(&self, misuse: &NonCgpTraitInCgpImpl) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{NON_CGP_TRAIT_IN_CGP_IMPL}] `#[cgp_impl]` can only implement a CGP component's \
                 provider trait, but `{}` is not a CGP component",
                misuse.trait_name,
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &NonCgpTraitInCgpImpl) -> SpanPolicy {
        // rustc's caret is already on the misused trait's name, and its "expected N generic
        // arguments" label does not fit the header.
        SpanPolicy::Primary
    }
}

/// Helps with a `#[cgp_impl]` header that names a trait of no component: make the trait a
/// component, or drop `#[cgp_impl]`.
#[cgp_impl(new HelpNonCgpTraitInCgpImpl)]
#[default_impl(NonCgpTraitInCgpImpl in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<NonCgpTraitInCgpImpl> {
    fn class_helps(&self, misuse: &NonCgpTraitInCgpImpl) -> Vec<String> {
        let NonCgpTraitInCgpImpl { trait_name } = misuse;
        vec![format!(
            "make `{trait_name}` a component, as in `#[cgp_component({trait_name}Provider)]`, and \
             implement its provider trait here (`impl {trait_name}Provider`), or drop \
             `#[cgp_impl]` and write a plain `impl` if it is an ordinary trait",
        )]
    }
}

/// Plans an inner-provider bound that names a consumer trait (`[CGP-E034]`).
#[cgp_impl(new PlanConsumerTraitInProviderBound)]
#[default_impl(ConsumerTraitInProviderBound in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<ConsumerTraitInProviderBound> {
    fn plan_class(&self, misuse: &ConsumerTraitInProviderBound) -> ClassPlan {
        let ConsumerTraitInProviderBound {
            consumer, provider, ..
        } = misuse;
        ClassPlan {
            header: format!(
                "[{CONSUMER_TRAIT_IN_PROVIDER_BOUND}] `{consumer}` is a consumer trait and cannot \
                 bound an inner provider; a higher-order provider imports its provider trait \
                 `{provider}`",
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &ConsumerTraitInProviderBound) -> SpanPolicy {
        // rustc's caret is already on the misused trait's name, and its "expected N generic
        // arguments" label does not fit the header.
        SpanPolicy::Primary
    }
}

/// Helps with an inner-provider bound that names a consumer trait: the provider trait to name.
#[cgp_impl(new HelpConsumerTraitInProviderBound)]
#[default_impl(ConsumerTraitInProviderBound in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<ConsumerTraitInProviderBound> {
    fn class_helps(&self, misuse: &ConsumerTraitInProviderBound) -> Vec<String> {
        let ConsumerTraitInProviderBound {
            consumer,
            provider,
            arguments,
        } = misuse;
        vec![format!(
            "name the provider trait in the bound, idiomatically `#[use_provider(… : {})]` (not \
             the consumer trait `{consumer}`)",
            with_arguments(provider, arguments),
        )]
    }
}
