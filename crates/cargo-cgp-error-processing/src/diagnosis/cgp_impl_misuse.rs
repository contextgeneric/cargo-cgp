//! The rustc-free model and wording for a `#[cgp_impl]` that names the wrong trait: a consumer
//! trait in its header or in an inner-provider bound, or a header trait that is no CGP component.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/trait-misuse.md` and the `CGP-E032`
//! to `CGP-E034` entries of `cgp-knowledge-base/cargo-cgp/error-code.md`.

use crate::code::{
    CONSUMER_TRAIT_IN_PROVIDER_BOUND, CONSUMER_TRAIT_IN_PROVIDER_IMPL, NON_CGP_TRAIT_IN_CGP_IMPL,
};
use crate::syntax::with_arguments;

/// A trait named where a `#[cgp_impl]` provider trait belongs: in the impl header, or in a
/// higher-order provider's inner-provider bound.
///
/// Each mistake's header replaces the raw `E0107`, naming the trait the programmer wrote instead of
/// the generated `__Context__` scaffolding the raw errors talk about, and its help states the fix
/// the raw errors never do. A trait the fix names carries the arguments the program wrote, so the
/// reader can type it as it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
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

/// The coded header for a consumer trait in a `#[cgp_impl]` header.
pub fn plan_consumer_trait_in_provider_impl(misuse: &ConsumerTraitInProviderImpl) -> String {
    let ConsumerTraitInProviderImpl {
        consumer, provider, ..
    } = misuse;
    format!(
        "[{CONSUMER_TRAIT_IN_PROVIDER_IMPL}] `{consumer}` is a consumer trait, but a `#[cgp_impl]` \
         provider must implement its provider trait `{provider}`",
    )
}

/// The `help` that names the provider trait a `#[cgp_impl]` header should target.
pub fn consumer_trait_in_provider_impl_help(misuse: &ConsumerTraitInProviderImpl) -> String {
    let ConsumerTraitInProviderImpl {
        consumer,
        provider,
        arguments,
    } = misuse;
    format!(
        "change the impl header to target the provider trait: `impl {}` (not `impl {}`)",
        with_arguments(provider, arguments),
        with_arguments(consumer, arguments),
    )
}

/// The coded header for a trait that is not a CGP component in a `#[cgp_impl]` header.
pub fn plan_non_cgp_trait_in_cgp_impl(misuse: &NonCgpTraitInCgpImpl) -> String {
    format!(
        "[{NON_CGP_TRAIT_IN_CGP_IMPL}] `#[cgp_impl]` can only implement a CGP component's provider \
         trait, but `{}` is not a CGP component",
        misuse.trait_name,
    )
}

/// The `help` that makes the trait a component, or drops `#[cgp_impl]`.
pub fn non_cgp_trait_in_cgp_impl_help(misuse: &NonCgpTraitInCgpImpl) -> String {
    let NonCgpTraitInCgpImpl { trait_name } = misuse;
    format!(
        "make `{trait_name}` a component, as in `#[cgp_component({trait_name}Provider)]`, and \
         implement its provider trait here (`impl {trait_name}Provider`), or drop `#[cgp_impl]` \
         and write a plain `impl` if it is an ordinary trait",
    )
}

/// The coded header for a consumer trait in an inner-provider bound.
pub fn plan_consumer_trait_in_provider_bound(misuse: &ConsumerTraitInProviderBound) -> String {
    let ConsumerTraitInProviderBound {
        consumer, provider, ..
    } = misuse;
    format!(
        "[{CONSUMER_TRAIT_IN_PROVIDER_BOUND}] `{consumer}` is a consumer trait and cannot bound an \
         inner provider; a higher-order provider imports its provider trait `{provider}`",
    )
}

/// The `help` that names the provider trait an inner-provider bound should name.
pub fn consumer_trait_in_provider_bound_help(misuse: &ConsumerTraitInProviderBound) -> String {
    let ConsumerTraitInProviderBound {
        consumer,
        provider,
        arguments,
    } = misuse;
    format!(
        "name the provider trait in the bound, idiomatically `#[use_provider(… : {})]` (not the \
         consumer trait `{consumer}`)",
        with_arguments(provider, arguments),
    )
}
