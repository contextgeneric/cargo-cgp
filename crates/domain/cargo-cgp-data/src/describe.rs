//! Wording the causes in extensible data.

use cargo_cgp_cause::{CauseDescriber, CauseDescriberComponent};
use cargo_cgp_phrase::quoted_list;
use cgp::prelude::*;

use crate::code::{
    DEP_DATA_TRAIT_UNIMPLEMENTED, DEP_FIELD_ALREADY_SET, DEP_FIELD_NOT_OPTIONAL,
    DEP_FIELDS_ARE_OPTIONAL, DEP_FIELDS_NOT_SET, DEP_MISSING_VARIANT, DEP_PARTIAL_LACKS_DATA_TRAIT,
    DEP_VARIANT_ALREADY_EXTRACTED, DEP_VARIANT_TYPE_MISMATCH, DEP_VARIANTS_NOT_EXTRACTED,
};
use crate::{
    DataTraitUnimplemented, FieldAlreadySet, FieldNotOptional, FieldsAreOptional, FieldsNotSet,
    MissingVariant, NeededState, PartialLacksDataTrait, VariantAlreadyExtracted,
    VariantTypeMismatch, VariantsNotExtracted,
};

/// Words a builder's field that is set twice.
#[cgp_impl(new DescribeFieldAlreadySet)]
impl CauseDescriber<FieldAlreadySet> {
    fn describe_cause(&self, cause: &FieldAlreadySet) -> String {
        format!("field `{}` of `{}` is already set", cause.name, cause.owner)
    }

    fn cause_code(&self, _cause: &FieldAlreadySet) -> &'static str {
        DEP_FIELD_ALREADY_SET
    }
}

/// Words the fields that a builder does not hold yet.
#[cgp_impl(new DescribeFieldsNotSet)]
impl CauseDescriber<FieldsNotSet> {
    fn describe_cause(&self, cause: &FieldsNotSet) -> String {
        let owner = &cause.owner;
        match cause.names.as_slice() {
            [one] => format!("field `{one}` of `{owner}` is not set"),
            names => format!("fields {} of `{owner}` are not set", quoted_list(names)),
        }
    }

    fn cause_code(&self, _cause: &FieldsNotSet) -> &'static str {
        DEP_FIELDS_NOT_SET
    }
}

/// Words a variant that the enum does not declare.
#[cgp_impl(new DescribeMissingVariant)]
impl CauseDescriber<MissingVariant> {
    fn describe_cause(&self, cause: &MissingVariant) -> String {
        format!("missing variant `{}` on `{}`", cause.name, cause.owner)
    }

    fn cause_code(&self, _cause: &MissingVariant) -> &'static str {
        DEP_MISSING_VARIANT
    }
}

/// Words a variant that is extracted twice.
#[cgp_impl(new DescribeVariantAlreadyExtracted)]
impl CauseDescriber<VariantAlreadyExtracted> {
    fn describe_cause(&self, cause: &VariantAlreadyExtracted) -> String {
        format!(
            "variant `{}` of `{}` is already extracted",
            cause.name, cause.owner
        )
    }

    fn cause_code(&self, _cause: &VariantAlreadyExtracted) -> &'static str {
        DEP_VARIANT_ALREADY_EXTRACTED
    }
}

/// Words the variants that an extractor still holds.
#[cgp_impl(new DescribeVariantsNotExtracted)]
impl CauseDescriber<VariantsNotExtracted> {
    fn describe_cause(&self, cause: &VariantsNotExtracted) -> String {
        let owner = &cause.owner;
        match cause.names.as_slice() {
            [one] => format!("variant `{one}` of `{owner}` is not extracted"),
            names => format!(
                "variants {} of `{owner}` are not extracted",
                quoted_list(names)
            ),
        }
    }

    fn cause_code(&self, _cause: &VariantsNotExtracted) -> &'static str {
        DEP_VARIANTS_NOT_EXTRACTED
    }
}

/// Words a payload of the wrong type by the type it has and the one required.
#[cgp_impl(new DescribeVariantTypeMismatch)]
impl CauseDescriber<VariantTypeMismatch> {
    fn describe_cause(&self, cause: &VariantTypeMismatch) -> String {
        format!(
            "variant `{}` on `{}` has type `{}`, but `{}` is required",
            cause.name, cause.owner, cause.actual, cause.expected
        )
    }

    fn cause_code(&self, _cause: &VariantTypeMismatch) -> &'static str {
        DEP_VARIANT_TYPE_MISMATCH
    }
}

/// Words a type without a trait that a data derive supplies.
#[cgp_impl(new DescribeDataTraitUnimplemented)]
impl CauseDescriber<DataTraitUnimplemented> {
    fn describe_cause(&self, cause: &DataTraitUnimplemented) -> String {
        format!(
            "`{}` does not implement `{}`",
            cause.owner, cause.trait_name
        )
    }

    fn cause_code(&self, _cause: &DataTraitUnimplemented) -> &'static str {
        DEP_DATA_TRAIT_UNIMPLEMENTED
    }
}

/// Words a builder's field that is not held as optional.
#[cgp_impl(new DescribeFieldNotOptional)]
impl CauseDescriber<FieldNotOptional> {
    fn describe_cause(&self, cause: &FieldNotOptional) -> String {
        format!(
            "field `{}` of `{}` is not optional",
            cause.name, cause.owner
        )
    }

    fn cause_code(&self, _cause: &FieldNotOptional) -> &'static str {
        DEP_FIELD_NOT_OPTIONAL
    }
}

/// Words a builder's fields that are held as optional, with the state that they have to be in.
#[cgp_impl(new DescribeFieldsAreOptional)]
impl CauseDescriber<FieldsAreOptional> {
    fn describe_cause(&self, cause: &FieldsAreOptional) -> String {
        let needed = match cause.needed {
            NeededState::Unset => "unset",
            NeededState::Set => "set",
        };
        let owner = &cause.owner;
        match cause.names.as_slice() {
            [one] => {
                format!("field `{one}` of `{owner}` is held as optional, but has to be {needed}")
            }
            names => format!(
                "fields {} of `{owner}` are held as optional, but have to be {needed}",
                quoted_list(names)
            ),
        }
    }

    fn cause_code(&self, _cause: &FieldsAreOptional) -> &'static str {
        DEP_FIELDS_ARE_OPTIONAL
    }
}

/// Words a partial value given where its struct or enum belongs.
#[cgp_impl(new DescribePartialLacksDataTrait)]
impl CauseDescriber<PartialLacksDataTrait> {
    fn describe_cause(&self, cause: &PartialLacksDataTrait) -> String {
        format!(
            "{} of `{}` does not implement `{}`",
            cause.kind.with_article(),
            cause.target,
            cause.trait_name
        )
    }

    fn cause_code(&self, _cause: &PartialLacksDataTrait) -> &'static str {
        DEP_PARTIAL_LACKS_DATA_TRAIT
    }
}
