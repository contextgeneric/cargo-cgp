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
mod statement_key;
mod wiring_name;

pub use attribute_naming::{AttributeSource, attribute_naming};
pub use code::{
    CGP_IMPL_PROVIDER_NOT_DECLARED, COMPONENT_NOT_IMPORTED, CONSUMER_TRAIT_AS_KEY,
    DERIVED_COMPONENT_NAME, KEY_NAMES_NO_COMPONENT, PATH_TYPE_NOT_DECLARED, PROVIDER_NOT_DECLARED,
    STATEMENT_ON_OTHER_KEY,
};
pub use consequence::is_unresolved_wiring_overflow;
pub use header_decision::{
    ClassifyDerivedComponentName, ClassifyKeyWithoutLifetimes, DerivesAnotherStruct, HeaderArgs,
    HeaderComponentMistake, PrivateComponent, ReportDerivedName, WordDerivedComponentName,
    derived_component,
};
pub use lifetimes_plan::{ElidedLifetimesPlan, HasLifetimesPlanType, PlanElidedLifetimes};
pub use name_facts::{
    AttributeReader, AttributeReaderComponent, CanCountImportPaths, CanFindHidingCrate,
    CanFindKeyedConsumer, CanFindNamedDefinitions, CanFindOtherEntry, CanFindProviderHeader,
    CanFindUsePlace, CanListComponents, CanListNameSlots, CanListParamNames, CanListProviderNames,
    CanListShortNames, CanListStatementKeys, CanPrintRequirement, CanReadAttribute,
    CanReadMarkedKey, CanReadScope, CanReadWrittenKey, CanRecognizeEditablePlace,
    CanRecognizeStatementKey, Component, ComponentLister, ComponentListerComponent,
    EditablePlaceRecognizer, EditablePlaceRecognizerComponent, EntryKey, HasComponentType,
    HasNameSlotType, HasProviderHeaderType, HasShortNameType, HasStatementKeyType, HasUsePlaceType,
    HidingCrateFinder, HidingCrateFinderComponent, ImportPathCounter, ImportPathCounterComponent,
    KeyedConsumerFinder, KeyedConsumerFinderComponent, MarkedKeyReader, MarkedKeyReaderComponent,
    NameSlot, NameSlotLister, NameSlotListerComponent, NamedDefinitionFinder,
    NamedDefinitionFinderComponent, OtherEntry, OtherEntryFinder, OtherEntryFinderComponent,
    ParamNameLister, ParamNameListerComponent, ProviderHeader, ProviderHeaderFinder,
    ProviderHeaderFinderComponent, ProviderNameLister, ProviderNameListerComponent,
    RequirementPrinter, RequirementPrinterComponent, ScopeReader, ScopeReaderComponent, ShortName,
    ShortNameLister, ShortNameListerComponent, StatementKey, StatementKeyLister,
    StatementKeyListerComponent, StatementKeyRecognizer, StatementKeyRecognizerComponent, UsePlace,
    UsePlaceFinder, UsePlaceFinderComponent, WrittenKeyReader, WrittenKeyReaderComponent,
};
pub use name_fix::{ImportEdit, ImportFix, NameFix, SimilarNameFix};
pub use name_slot::{CanNameComponentOfConsumer, ClassifyConsumerTraitAsKey, NameSlotAt};
pub use name_stages::{
    ConsumerTraitAsKeyStage, DerivedComponentNameStage, DetectDerivedName, DetectedDerivedName,
    HasReportedHeaders, StatementOnOtherKeyStage, UnresolvedWiringOverflowStage,
};
pub use names_plan::{
    ComponentMeant, HasNamesPlanType, HasNamesPlannerType, IsNameDeclared, MeantComponent,
    NameAction, NamesPlanner, PlanComponentNamed, PlanHeaderName, PlanKeyName, PlanPathName,
    PlanProviderName, PlanShortName, PlanUnresolvedNames, PlanValueName, RecordUnprovable,
    RepeatsEarlierName, ShortNamesMeant, UnprovableRequirements, UnresolvedNameCandidate,
    UnresolvedNamesPlan,
};
pub use signals::{
    is_missing_generics_text, is_missing_type_parameter_help_text, is_statement_guard_text,
    is_unmarked_provider_text, unresolved_module_type_in_text,
};
pub use statement_key::{
    ClassifyStatementKey, HelpStatementOnOtherKey, NamedInStatement, PlanStatementOnOtherKey,
    SimilarShortName, SimilarShortNames, StatementKeyError, StatementOnOtherKey, WordStatementKey,
};
pub use wiring_name::{
    COMPONENT_IMPORT_FIX_MESSAGE, CgpImplProviderNotDeclared, ComponentNotImported,
    ComponentNotInModule, ComponentPrivate, ConsumerTraitAsKey, DerivedComponentName,
    HelpCgpImplProviderNotDeclared, HelpComponentNotImported, HelpComponentNotInModule,
    HelpComponentPrivate, HelpConsumerTraitAsKey, HelpDerivedComponentName,
    HelpKeyNamesNoComponent, HelpMisspelledKey, HelpMisspelledTypeName, HelpPathTypeNotDeclared,
    HelpProviderNotDeclared, HelpTypeNotImported, KeyNamesNoComponent, MisspelledKey,
    MisspelledTypeName, PathTypeNotDeclared, PlanCgpImplProviderNotDeclared,
    PlanComponentNotImported, PlanComponentNotInModule, PlanComponentPrivate,
    PlanConsumerTraitAsKey, PlanDerivedComponentName, PlanKeyNamesNoComponent, PlanMisspelledKey,
    PlanMisspelledTypeName, PlanPathTypeNotDeclared, PlanProviderNotDeclared, PlanTypeNotImported,
    ProviderNotDeclared, SHORT_NAME_IMPORT_FIX_MESSAGE, SIMILAR_COMPONENT_MESSAGE,
    SIMILAR_TYPE_MESSAGE, TypeNotImported, UnresolvedWiringName, component_import_line,
};
