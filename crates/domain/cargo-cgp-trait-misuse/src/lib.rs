#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod cgp_impl_decision;
mod cgp_impl_misuse;
mod cgp_impl_stage;
mod code;
mod macro_less_provider;
mod misuse_facts;
mod provider_impl_decision;
mod provider_impl_stage;
mod provider_trait_in_uses;
mod uses_decision;
mod uses_stage;

pub use cgp_impl_decision::{
    CgpImplMisusesOf, ClassifyHeaderTrait, ClassifyInnerBound, DetectCgpImplMisuses,
    DetectedCgpImplMisuse, TraitNameAround, WrittenArguments,
};
pub use cgp_impl_misuse::{
    CgpImplMisuse, ConsumerTraitInProviderBound, ConsumerTraitInProviderImpl,
    HelpConsumerTraitInProviderBound, HelpConsumerTraitInProviderImpl, HelpNonCgpTraitInCgpImpl,
    NonCgpTraitInCgpImpl, PlanConsumerTraitInProviderBound, PlanConsumerTraitInProviderImpl,
    PlanNonCgpTraitInCgpImpl,
};
pub use cgp_impl_stage::{
    CgpImplMisuseStage, CgpImplMisuses, DetectMisusesOnce, HasCgpImplMisuses, IsCgpImplSibling,
    IsMisdirectedImpl,
};
pub use code::{
    CONSUMER_TRAIT_IN_PROVIDER_BOUND, CONSUMER_TRAIT_IN_PROVIDER_IMPL, NON_CGP_TRAIT_IN_CGP_IMPL,
    PROVIDER_IMPL_WITHOUT_MACRO, PROVIDER_TRAIT_IN_USES,
};
pub use macro_less_provider::{
    HelpProviderImplWithoutMacro, PlanProviderImplWithoutMacro, ProviderImplWithoutMacro,
};
pub use misuse_facts::{
    ArgumentKind, BoundedType, CanCountTypeParams, CanListContextImpls, CanListTypeImpls,
    CanRecognizeMissingMarker, ContextImpl, ContextImplLister, ContextImplListerComponent,
    HasWrittenImplTypes, ImplForType, MissingMarkerRecognizer, MissingMarkerRecognizerComponent,
    SelfType, TypeImplLister, TypeImplListerComponent, TypeParamCounter, TypeParamCounterComponent,
    WrittenArgument, WrittenBound, WrittenTrait,
};
pub use provider_impl_decision::{ClassifyProviderImplWithoutMacro, DetectedMacrolessImpl};
pub use provider_impl_stage::{
    DetectMacrolessProvider, FollowsFromMissingMacro, HasMissingMarkerImpls, MissingMarkerImpl,
    ReportMacrolessProvider, remember_missing_marker,
};
pub use provider_trait_in_uses::{
    HelpProviderTraitInUses, PlanProviderTraitInUses, ProviderTraitInUses,
};
pub use uses_decision::{ClassifyProviderTraitInUses, lacks_only_the_context};
pub use uses_stage::ProviderTraitInUsesStage;
