//! Wording the causes in a struct's field.

use cargo_cgp_cause::{CauseDescriber, CauseDescriberComponent};
use cargo_cgp_phrase::{quoted_list, required_type};
use cgp::prelude::*;

use crate::code::{
    DEP_COPIED_FIELD_NOT_COPY, DEP_FIELD_TYPE_MISMATCH, DEP_MISSING_FIELD,
    DEP_UNIMPLEMENTED_ACCESSOR,
};
use crate::{CopiedFieldNotCopy, Field, FieldIssue, FieldTypeMismatch, UnderivedFields};

/// Words a field that is missing or underived, or that a struct of another crate does not give.
#[cgp_impl(new DescribeField)]
impl CauseDescriber<Field> {
    fn describe_cause(&self, cause: &Field) -> String {
        let Field { name, owner, .. } = cause;
        match &cause.issue {
            FieldIssue::Missing => format!("missing field `{name}` on `{owner}`"),
            FieldIssue::Present | FieldIssue::PresentViaDeref { .. } => {
                format!("`HasField` not derived for field `{name}` of `{owner}`")
            }
            FieldIssue::Foreign { holder } => {
                format!(
                    "the field `{name}` is not available on `{holder}`, a type of another crate"
                )
            }
        }
    }

    fn cause_code(&self, cause: &Field) -> &'static str {
        match cause.issue {
            FieldIssue::Missing | FieldIssue::Foreign { .. } => DEP_MISSING_FIELD,
            FieldIssue::Present | FieldIssue::PresentViaDeref { .. } => DEP_UNIMPLEMENTED_ACCESSOR,
        }
    }
}

/// Words a field of the wrong type by the type it has and the one required.
#[cgp_impl(new DescribeFieldTypeMismatch)]
impl CauseDescriber<FieldTypeMismatch> {
    fn describe_cause(&self, cause: &FieldTypeMismatch) -> String {
        let required = required_type(&cause.expected, cause.expected_normalized.as_deref());
        format!(
            "field `{}` on `{}` has type `{}`, but {required} is required",
            cause.name, cause.owner, cause.actual
        )
    }

    fn cause_code(&self, _cause: &FieldTypeMismatch) -> &'static str {
        DEP_FIELD_TYPE_MISMATCH
    }
}

/// Words several fields that one struct does not derive.
#[cgp_impl(new DescribeUnderivedFields)]
impl CauseDescriber<UnderivedFields> {
    fn describe_cause(&self, cause: &UnderivedFields) -> String {
        format!(
            "`HasField` not derived for fields {} of `{}`",
            quoted_list(&cause.names),
            cause.owner
        )
    }

    fn cause_code(&self, _cause: &UnderivedFields) -> &'static str {
        DEP_UNIMPLEMENTED_ACCESSOR
    }
}

/// Words a field read by value whose type is not `Copy`.
#[cgp_impl(new DescribeCopiedFieldNotCopy)]
impl CauseDescriber<CopiedFieldNotCopy> {
    fn describe_cause(&self, cause: &CopiedFieldNotCopy) -> String {
        format!(
            "the field `{}` of `{}` is read by value, and `{}` is not `Copy`",
            cause.field, cause.owner, cause.field_ty
        )
    }

    fn cause_code(&self, _cause: &CopiedFieldNotCopy) -> &'static str {
        DEP_COPIED_FIELD_NOT_COPY
    }
}
