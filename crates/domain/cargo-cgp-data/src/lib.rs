#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod answer;
mod builder_cause;
mod code;
mod data_bound;
mod data_call;
mod data_cause;
mod describe;
mod fix;
mod group_cause;
mod groups;
mod help;
mod leaf_cases;
mod leaves;
mod member;
mod missing_trait;
mod partial_kind;
mod steps;
mod variant_cause;

pub use answer::OmitUnsetFieldStep;
pub use builder_cause::{CanNameUnknownField, CanNameUnsetRead};
pub use code::{
    DEP_DATA_TRAIT_UNIMPLEMENTED, DEP_FIELD_ALREADY_SET, DEP_FIELD_NOT_OPTIONAL,
    DEP_FIELDS_ARE_OPTIONAL, DEP_FIELDS_NOT_SET, DEP_MISSING_VARIANT, DEP_PARTIAL_LACKS_DATA_TRAIT,
    DEP_VARIANT_ALREADY_EXTRACTED, DEP_VARIANT_TYPE_MISMATCH, DEP_VARIANTS_NOT_EXTRACTED,
};
pub use data_bound::{
    CanReadDataBound, DataBound, DataBoundReader, DataBoundReaderComponent, DataOperation,
    HasDataBoundType,
};
pub use data_call::{
    CanFindOptionalConversion, CanFindPartialCounterpart, CanNameOnlyMethod, DataCall,
    HasDataCallType, OnlyMethodNamer, OnlyMethodNamerComponent, OptionalConversionFinder,
    OptionalConversionFinderComponent, PartialCounterpartFinder, PartialCounterpartFinderComponent,
};
pub use data_cause::CanNameDataCause;
pub use describe::{
    DescribeDataTraitUnimplemented, DescribeFieldAlreadySet, DescribeFieldNotOptional,
    DescribeFieldsAreOptional, DescribeFieldsNotSet, DescribeMissingVariant,
    DescribePartialLacksDataTrait, DescribeVariantAlreadyExtracted, DescribeVariantTypeMismatch,
    DescribeVariantsNotExtracted,
};
pub use fix::{FieldSteps, StepsFix, SuggestedCall};
pub use group_cause::GroupDataTraitUnimplemented;
pub use help::{
    HelpDataTraitUnimplemented, HelpFieldAlreadySet, HelpFieldNotOptional, HelpFieldsNotSet,
    HelpMissingVariant, HelpPartialLacksDataTrait,
};
pub use leaf_cases::{ClassifyDataBound, ClassifyUnknownField, ClassifyUnsetField};
pub use leaves::{
    DataLeaf, DataTraitUnimplemented, FieldAlreadySet, FieldNotOptional, FieldsAreOptional,
    FieldsNotSet, MissingVariant, NeededState, PartialLacksDataTrait, VariantAlreadyExtracted,
    VariantTypeMismatch, VariantsNotExtracted,
};
pub use member::{
    CanFindSimilarVariant, CanReadRequiredState, RequiredStateReader, RequiredStateReaderComponent,
    SimilarVariantFinder, SimilarVariantFinderComponent,
};
pub use steps::{CanListFieldSteps, FieldStepLister, FieldStepListerComponent};
