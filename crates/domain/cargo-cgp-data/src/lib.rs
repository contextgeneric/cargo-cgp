#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod answer;
mod code;
mod describe;
mod fix;
mod groups;
mod help;
mod leaves;

pub use answer::OmitUnsetFieldStep;
pub use code::{
    DEP_DATA_TRAIT_UNIMPLEMENTED, DEP_FIELD_ALREADY_SET, DEP_FIELD_NOT_OPTIONAL,
    DEP_FIELDS_NOT_SET, DEP_MISSING_VARIANT, DEP_PARTIAL_LACKS_DATA_TRAIT,
    DEP_VARIANT_ALREADY_EXTRACTED, DEP_VARIANT_TYPE_MISMATCH, DEP_VARIANTS_NOT_EXTRACTED,
};
pub use describe::{
    DescribeDataTraitUnimplemented, DescribeFieldAlreadySet, DescribeFieldNotOptional,
    DescribeFieldsNotSet, DescribeMissingVariant, DescribePartialLacksDataTrait,
    DescribeVariantAlreadyExtracted, DescribeVariantTypeMismatch, DescribeVariantsNotExtracted,
};
pub use fix::{FieldSteps, StepsFix, SuggestedCall};
pub use help::{
    HelpDataTraitUnimplemented, HelpFieldAlreadySet, HelpFieldNotOptional, HelpFieldsNotSet,
    HelpMissingVariant, HelpPartialLacksDataTrait,
};
pub use leaves::{
    DataLeaf, DataTraitUnimplemented, FieldAlreadySet, FieldNotOptional, FieldsNotSet,
    MissingVariant, PartialLacksDataTrait, VariantAlreadyExtracted, VariantTypeMismatch,
    VariantsNotExtracted,
};
