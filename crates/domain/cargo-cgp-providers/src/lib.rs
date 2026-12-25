#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod adapters;
mod answer;
mod code;
mod core_provider;
mod delegate_leaf_shape;
mod describe;
mod fix;
mod hand_wiring;
mod help;
mod leaf_cases;
mod leaves;
mod other_arguments;
mod provided_components;
mod provider_slot;
mod reconcile;
mod unmet_lookup;
mod unmet_lookup_cause;

pub use adapters::{
    AdapterReader, AdapterReaderComponent, CanCheckSlot, CanFindWrappingAdapters, CanReadAdapters,
    SlotChecker, SlotCheckerComponent,
};
pub use answer::RecognizeNotAProvider;
pub use code::{
    DEP_NOT_A_PROVIDER, DEP_PROVIDER_FOR_OTHER_ARGUMENTS, DEP_WIRING_WITHOUT_PROVIDER_FOR,
};
pub use core_provider::{
    CanDecideCoreProviderHint, CanReadCoreProvider, CoreProvider, CoreProviderReader,
    CoreProviderReaderComponent,
};
pub use delegate_leaf_shape::{CanDecideDelegateLeaf, DelegateLeafShape};
pub use describe::{
    DescribeNotAProvider, DescribeProviderForOtherArguments, DescribeWiringWithoutProviderFor,
};
pub use fix::{Adapter, CoreProviderHint, NotAProviderFix, ProvidedComponent};
pub use hand_wiring::{
    CanDecideHandWiring, CanFindProviderForImpl, CanMatchKey, CanReadProviderRequirement,
    CanReadWrittenDelegate, KeyMatcher, KeyMatcherComponent, ProviderForImplFinder,
    ProviderForImplFinderComponent, ProviderRequirementReader, ProviderRequirementReaderComponent,
    WrittenDelegateReader, WrittenDelegateReaderComponent,
};
pub use help::{HelpNotAProvider, HelpWiringWithoutProviderFor};
pub use leaf_cases::{ClassifyUnmetLookup, ExplainHandWiring};
pub use leaves::{NotAProvider, ProviderForOtherArguments, ProviderLeaf, WiringWithoutProviderFor};
pub use other_arguments::{CanMatchImpls, ImplMatcher, ImplMatcherComponent, JudgeEachArgument};
pub use provided_components::{
    CanFindProvidedComponents, CanFindProvidedTraits, ProvidedTraitFinder,
    ProvidedTraitFinderComponent,
};
pub use provider_slot::{
    CanReadProviderSlot, HasProviderSlotType, ProviderSlot, ProviderSlotReader,
    ProviderSlotReaderComponent,
};
pub use reconcile::ReconcileNotAProvider;
pub use unmet_lookup::{
    BlanketDeadEndRecognizer, BlanketDeadEndRecognizerComponent, CanFindOtherArguments,
    CanNameTrait, CanReadUnmetLookup, CanRecognizeBlanketDeadEnd, CanRecognizeDispatchLookup,
    DispatchLookupRecognizer, DispatchLookupRecognizerComponent, HasUnmetLookupType,
    OtherArgumentsFinder, OtherArgumentsFinderComponent, TraitNamer, TraitNamerComponent,
    UnmetLookup, UnmetLookupReader, UnmetLookupReaderComponent,
};
pub use unmet_lookup_cause::{
    CanNameNotAProvider, CanNameUnmetLookup, RecognizeLookupWithoutShape,
};
