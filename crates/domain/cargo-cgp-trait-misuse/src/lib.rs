#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod cgp_impl_misuse;
mod code;
mod macro_less_provider;
mod provider_trait_in_uses;

pub use cgp_impl_misuse::{
    CgpImplMisuse, ConsumerTraitInProviderBound, ConsumerTraitInProviderImpl, NonCgpTraitInCgpImpl,
    PlanConsumerTraitInProviderBound, PlanConsumerTraitInProviderImpl, PlanNonCgpTraitInCgpImpl,
    consumer_trait_in_provider_bound_help, consumer_trait_in_provider_impl_help,
    non_cgp_trait_in_cgp_impl_help, plan_consumer_trait_in_provider_bound,
    plan_consumer_trait_in_provider_impl, plan_non_cgp_trait_in_cgp_impl,
};
pub use code::{
    CONSUMER_TRAIT_IN_PROVIDER_BOUND, CONSUMER_TRAIT_IN_PROVIDER_IMPL, NON_CGP_TRAIT_IN_CGP_IMPL,
    PROVIDER_IMPL_WITHOUT_MACRO, PROVIDER_TRAIT_IN_USES,
};
pub use macro_less_provider::{
    PlanProviderImplWithoutMacro, ProviderImplWithoutMacro, plan_provider_impl_without_macro,
    provider_impl_without_macro_help,
};
pub use provider_trait_in_uses::{
    PlanProviderTraitInUses, ProviderTraitInUses, plan_provider_trait_in_uses,
    provider_trait_in_uses_help,
};
