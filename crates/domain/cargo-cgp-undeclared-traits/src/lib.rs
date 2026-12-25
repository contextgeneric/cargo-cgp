#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod call_facts;
mod code;
mod missing_use_provider;
mod missing_use_provider_decision;
mod missing_use_provider_stage;
mod undeclared_trait;
mod undeclared_trait_decision;
mod undeclared_trait_stage;

pub use call_facts::{
    BlanketTraitRecognizer, BlanketTraitRecognizerComponent, BodyCall, BodyCallLister,
    BodyCallListerComponent, BoundedTypeLister, BoundedTypeListerComponent, CallTypeProvider,
    CallTypeProviderComponent, CanFindImplParam, CanListBodyCalls, CanListBoundedTypes,
    CanListTraitFunctions, CanListTraitParams, CanLocateDefinition, CanNameTypeParam,
    CanPrintTraitBound, CanReadFixedArguments, CanReadImplHeader, CanReadReceiverType,
    CanRecognizeBlanketTrait, DefinitionLocator, DefinitionLocatorComponent, FixedArgumentReader,
    FixedArgumentReaderComponent, HasBodyCallTypes, HasCallType, ImplHeader, ImplHeaderReader,
    ImplHeaderReaderComponent, ImplParamFinder, ImplParamFinderComponent, ReceiverType,
    ReceiverTypeReader, ReceiverTypeReaderComponent, TraitBoundPrinter, TraitBoundPrinterComponent,
    TraitFunction, TraitFunctionLister, TraitFunctionListerComponent, TraitParam, TraitParamLister,
    TraitParamListerComponent, TypeParamNamer, TypeParamNamerComponent, WrittenType,
};
pub use code::{INNER_PROVIDER_NOT_IMPORTED, UNDECLARED_TRAIT};
pub use missing_use_provider::{
    MissingUseProvider, PlanMissingUseProvider, missing_use_provider_help,
    plan_missing_use_provider,
};
pub use missing_use_provider_decision::{
    CalledProviderTrait, ClassifyMissingUseProvider, WriteUseProviderBound,
};
pub use missing_use_provider_stage::MissingUseProviderStage;
pub use undeclared_trait::{
    PlanUndeclaredTrait, UndeclaredTrait, plan_undeclared_trait, undeclared_trait_help,
};
pub use undeclared_trait_decision::{
    CandidateTraits, ClassifyUndeclaredTrait, GeneratedContext, IsCalledOnContext, IsNamedContext,
    QualifiedCallTraits, WriteUsesBound,
};
pub use undeclared_trait_stage::UndeclaredTraitStage;
