#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod attribute_naming;
mod code;
mod consequence;
mod header_decision;
mod lifetimes_plan;
mod name_facts;
mod name_fix;
mod name_slot;
mod name_stages;
mod names_plan;
mod signals;
mod wiring_name;

pub use attribute_naming::{AttributeNaming, AttributePlace, AttributeSource, attribute_naming};
pub use code::{
    CGP_IMPL_PROVIDER_NOT_DECLARED, COMPONENT_NOT_IMPORTED, CONSUMER_TRAIT_AS_KEY,
    DERIVED_COMPONENT_NAME, KEY_NAMES_NO_COMPONENT, PATH_TYPE_NOT_DECLARED, PROVIDER_NOT_DECLARED,
};
pub use consequence::is_unresolved_wiring_overflow;
pub use header_decision::{
    ClassifyDerivedComponentName, ClassifyKeyWithoutLifetimes, DerivedComponentFix,
    DerivesAnotherStruct, HeaderArgs, HeaderComponentMistake, PrivateComponent, ReportDerivedName,
    WordDerivedComponentName, derived_component,
};
pub use lifetimes_plan::{ElidedLifetimesPlan, HasLifetimesPlanType, PlanElidedLifetimes};
pub use name_facts::{
    AttributeReader, AttributeReaderComponent, CanCountImportPaths, CanFindHidingCrate,
    CanFindKeyedConsumer, CanFindNamedDefinitions, CanFindOtherEntry, CanFindProviderHeader,
    CanFindUsePlace, CanListComponents, CanListNameSlots, CanListParamNames, CanListProviderNames,
    CanPrintRequirement, CanReadAttribute, CanReadMarkedKey, CanReadScope, CanReadWrittenKey,
    CanRecognizeEditablePlace, Component, ComponentLister, ComponentListerComponent,
    EditablePlaceRecognizer, EditablePlaceRecognizerComponent, EntryKey, HasComponentType,
    HasNameSlotType, HasProviderHeaderType, HasUsePlaceType, HidingCrateFinder,
    HidingCrateFinderComponent, ImportPathCounter, ImportPathCounterComponent, KeyedConsumerFinder,
    KeyedConsumerFinderComponent, MarkedKeyReader, MarkedKeyReaderComponent, NameSlot,
    NameSlotLister, NameSlotListerComponent, NamedDefinitionFinder, NamedDefinitionFinderComponent,
    OtherEntry, OtherEntryFinder, OtherEntryFinderComponent, ParamNameLister,
    ParamNameListerComponent, ProviderHeader, ProviderHeaderFinder, ProviderHeaderFinderComponent,
    ProviderNameLister, ProviderNameListerComponent, RequirementPrinter,
    RequirementPrinterComponent, ScopeReader, ScopeReaderComponent, UsePlace, UsePlaceFinder,
    UsePlaceFinderComponent, WrittenKeyReader, WrittenKeyReaderComponent,
};
pub use name_fix::{ImportEdit, ImportFix, NameFix, SimilarComponentFix};
pub use name_slot::{CanNameComponentOfConsumer, ClassifyConsumerTraitAsKey, NameSlotAt};
pub use name_stages::{
    ConsumerTraitAsKeyStage, DerivedComponentNameStage, DetectDerivedName, DetectedDerivedName,
    HasReportedHeaders, UnresolvedWiringOverflowStage,
};
pub use names_plan::{
    ComponentMeant, HasNamesPlanType, HasNamesPlannerType, IsNameDeclared, MeantComponent,
    NameAction, NamesPlanner, PlanComponentNamed, PlanHeaderName, PlanKeyName, PlanPathName,
    PlanProviderName, PlanUnresolvedNames, PlanValueName, RecordUnprovable, RepeatsEarlierName,
    UnprovableRequirements, UnresolvedNameCandidate, UnresolvedNamesPlan,
};
pub use signals::{
    is_missing_generics_text, is_missing_type_parameter_help_text, is_unmarked_provider_text,
    unresolved_module_type_in_text,
};
pub use wiring_name::{
    COMPONENT_IMPORT_FIX_MESSAGE, CgpImplProviderNotDeclared, ComponentNotImported,
    ComponentNotInModule, ComponentPrivate, ConsumerTraitAsKey, DerivedComponentName,
    KeyNamesNoComponent, MisspelledKey, PathTypeNotDeclared, PlanCgpImplProviderNotDeclared,
    PlanComponentNotImported, PlanComponentNotInModule, PlanComponentPrivate,
    PlanConsumerTraitAsKey, PlanDerivedComponentName, PlanKeyNamesNoComponent, PlanMisspelledKey,
    PlanPathTypeNotDeclared, PlanProviderNotDeclared, ProviderNotDeclared,
    SIMILAR_COMPONENT_MESSAGE, UnresolvedWiringName, cgp_impl_provider_not_declared_help,
    component_import_line, component_not_imported_help, component_not_in_module_help,
    component_not_in_module_note, component_private_help, consumer_trait_as_key_help,
    derived_component_name_fix_message, derived_component_name_help, derived_component_name_note,
    key_names_no_component_help, path_type_not_declared_help, plan_cgp_impl_provider_not_declared,
    plan_component_not_imported, plan_component_not_in_module, plan_component_private,
    plan_consumer_trait_as_key, plan_derived_component_name, plan_key_names_no_component,
    plan_path_type_not_declared, plan_provider_not_declared, provider_not_declared_help,
};
