//! Wording the causes in the payload of a dispatched variant.

use cgp::prelude::*;

use crate::code::DEP_PAYLOAD_WITHOUT_TRAIT;
use crate::diagnosis::cause::{CauseDescriber, CauseDescriberComponent};
use crate::diagnosis::leaf::{FieldlessVariant, PayloadWithoutTrait};

/// Words a payload without the dispatched trait.
#[cgp_impl(new DescribePayloadWithoutTrait)]
impl CauseDescriber<PayloadWithoutTrait> {
    fn describe_cause(&self, cause: &PayloadWithoutTrait) -> String {
        format!(
            "the payload `{}` of the variant `{}` does not implement `{}`",
            cause.payload, cause.variant, cause.trait_name
        )
    }

    fn cause_code(&self, _cause: &PayloadWithoutTrait) -> &'static str {
        DEP_PAYLOAD_WITHOUT_TRAIT
    }
}

/// Words a fieldless variant under a dispatch walk.
#[cgp_impl(new DescribeFieldlessVariant)]
impl CauseDescriber<FieldlessVariant> {
    fn describe_cause(&self, cause: &FieldlessVariant) -> String {
        format!(
            "the fieldless variant `{}` has no payload that implements `{}`",
            cause.variant, cause.trait_name
        )
    }

    fn cause_code(&self, _cause: &FieldlessVariant) -> &'static str {
        DEP_PAYLOAD_WITHOUT_TRAIT
    }
}
