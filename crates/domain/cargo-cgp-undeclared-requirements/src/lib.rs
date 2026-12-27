#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod definition_facts;
mod enclosing_definition;
mod ill_formed_type_stage;
mod lifetime_instance;
mod misspelling_decision;
mod requirement;
mod requirement_decision;
mod requirement_stage;
mod signals;
mod unimported;
mod unimported_decision;
mod unimported_memory;
mod unimported_stage;
mod use_type_misspelling;

pub use code::{ABSTRACT_TYPE_NOT_IMPORTED, UNDECLARED_REQUIREMENT};
pub use definition_facts::{
    AssociatedTypeLister, AssociatedTypeListerComponent, BareTypeLister, BareTypeListerComponent,
    BlanketImplLister, BlanketImplListerComponent, BoundDeclarationChecker,
    BoundDeclarationCheckerComponent, CanCheckBoundDeclaration, CanListAssociatedTypes,
    CanListBareTypes, CanListBlanketImpls, CanListContextParamImpls, CanListItemsAround,
    CanListNamedItems, CanListTraitRequirements, CanPrintContextBound, CanPrintErrorBounds,
    CanReadPathTrait, CanReadPrecedingText, CanSearchTraits, ContextBoundPrinter,
    ContextBoundPrinterComponent, ContextParamImpl, ContextParamImplLister,
    ContextParamImplListerComponent, ErrorBound, ErrorBoundPrinter, ErrorBoundPrinterComponent,
    HasDefinitionTypes, ItemAround, ItemsAroundLister, ItemsAroundListerComponent, NamedItemLister,
    NamedItemListerComponent, PathTraitReader, PathTraitReaderComponent, PrecedingTextReader,
    PrecedingTextReaderComponent, TraitRequirement, TraitRequirementLister,
    TraitRequirementListerComponent, TraitSearcher, TraitSearcherComponent,
};
pub use enclosing_definition::{EnclosingDefinition, ImportableType};
pub use ill_formed_type_stage::IllFormedTypeStage;
pub use lifetime_instance::is_instance_over_lifetimes;
pub use misspelling_decision::{ClassifyUseTypeMisspelling, MeantAssociatedType, imports_type};
pub use requirement::{
    Declaration, PlanUndeclaredRequirement, Requirement, UndeclaredRequirement,
    plan_undeclared_requirement, undeclared_requirement_helps,
};
pub use requirement_decision::{
    ClassifyUndeclaredRequirement, ContextImplsAt, DetectedUndeclaredRequirement, UnmetRequirement,
    UnmetRequirements, is_ill_formed_by_requirements, names_requirement_text, share_a_name,
};
pub use requirement_stage::{
    ConvertUnresolvedType, DetectUndeclared, IsExplainedByUse, UndeclaredRequirementStage,
};
pub use signals::{
    ill_formed_type_in_text, names_context_bound_text, names_ill_formed_context_type_text,
    required_impl_in_text, unresolved_assoc_type_in_text,
};
pub use unimported::{
    PlanUnimportedAbstractType, UnimportedAbstractType, plan_unimported_abstract_type,
    unimported_abstract_type_help,
};
pub use unimported_decision::{
    BareUses, ClassifyUnimportedAbstractType, DetectedUnimportedAbstractType, ImportedTypeTrait,
};
pub use unimported_memory::{AbstractTypeUse, HasUnimportedMemory, UnimportedMemory};
pub use unimported_stage::{
    DetectUnimported, DropUnresolvedTypes, IsUnresolvedTypeAt, UnimportedAbstractTypeStage,
};
pub use use_type_misspelling::{UseTypeMisspelling, use_type_misspelling_help};
