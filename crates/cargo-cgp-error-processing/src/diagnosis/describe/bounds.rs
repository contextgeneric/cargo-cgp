//! Wording the causes in a bound.

use cgp::prelude::*;

use crate::code::{DEP_ASSOC_TYPE_MISMATCH, DEP_ORDINARY_BOUND, DEP_UNBOUNDED_PARAMETER};
use crate::diagnosis::cause::{CauseDescriber, CauseDescriberComponent};
use crate::diagnosis::leaf::{AssocTypeMismatch, Bound, UnboundedParameter};
use crate::diagnosis::wording::required_type;

/// What an associated type is called in a message: `abstract type` when it belongs to a CGP
/// abstract-type component (a context *chooses* its concrete type by wiring), and `associated type`
/// for any other trait, where no such choice exists.
pub fn assoc_type_noun(component: Option<&str>) -> &'static str {
    match component {
        Some(_) => "abstract type",
        None => "associated type",
    }
}

/// Words a bound that a generic item's type parameter lacks.
#[cgp_impl(new DescribeUnboundedParameter)]
impl CauseDescriber<UnboundedParameter> {
    fn describe_cause(&self, cause: &UnboundedParameter) -> String {
        format!(
            "the type parameter `{}` of `{}` is not bounded by `{}`",
            cause.param, cause.item, cause.trait_name
        )
    }

    fn cause_code(&self, _cause: &UnboundedParameter) -> &'static str {
        DEP_UNBOUNDED_PARAMETER
    }
}

/// Words an associated type of the wrong type by the type it is and the one required.
#[cgp_impl(new DescribeAssocTypeMismatch)]
impl CauseDescriber<AssocTypeMismatch> {
    fn describe_cause(&self, cause: &AssocTypeMismatch) -> String {
        let AssocTypeMismatch {
            assoc,
            trait_name,
            owner,
            actual,
            ..
        } = cause;
        let noun = assoc_type_noun(cause.component.as_deref());
        let required = required_type(&cause.expected, cause.expected_normalized.as_deref());
        format!(
            "{noun} `{assoc}` of `{trait_name}` on `{owner}` is `{actual}`, but {required} is required"
        )
    }

    fn cause_code(&self, _cause: &AssocTypeMismatch) -> &'static str {
        DEP_ASSOC_TYPE_MISMATCH
    }
}

/// Words an ordinary bound in the compiler's own sentence.
#[cgp_impl(new DescribeBound)]
impl CauseDescriber<Bound> {
    fn describe_cause(&self, cause: &Bound) -> String {
        format!("the trait bound `{}` is not satisfied", cause.summary)
    }

    fn cause_code(&self, _cause: &Bound) -> &'static str {
        DEP_ORDINARY_BOUND
    }
}
