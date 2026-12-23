//! Helping with the causes in the payload of a dispatched variant.

use cgp::prelude::*;

use crate::diagnosis::cause::{CauseHelper, CauseHelperComponent};
use crate::diagnosis::leaf::{FieldlessVariant, PayloadWithoutTrait};
use crate::diagnosis::wording::{
    Grouped, Help, fieldless_variant_lead, implement_for_payload_help, payload_lead,
};

/// Helps with a payload without the dispatched trait.
#[cgp_impl(new HelpPayloadWithoutTrait)]
impl CauseHelper<PayloadWithoutTrait> {
    fn cause_helps(&self, cause: &PayloadWithoutTrait) -> Vec<Help> {
        let PayloadWithoutTrait {
            payload,
            variant,
            trait_name,
            owner,
            fix,
        } = cause;
        if fix.local {
            let owner = owner.as_deref();
            let implement = implement_for_payload_help(trait_name, owner, payload);
            return vec![Help::Grouped(implement)];
        }
        vec![Help::Whole(format!(
            "hold `{payload}` in a payload struct, as `{variant}({variant})` with \
             `pub struct {variant}(pub {payload});`, and implement `{trait_name}` for `{variant}`; \
             an impl for `{payload}` conflicts with the macro's blanket impl"
        ))]
    }

    fn shared_lead(&self, cause: &PayloadWithoutTrait) -> Option<Grouped> {
        Some(payload_lead(&cause.trait_name, &cause.payload))
    }
}

/// Helps with a fieldless variant under a dispatch walk.
#[cgp_impl(new HelpFieldlessVariant)]
impl CauseHelper<FieldlessVariant> {
    fn cause_helps(&self, cause: &FieldlessVariant) -> Vec<Help> {
        let FieldlessVariant {
            variant,
            trait_name,
            ..
        } = cause;
        vec![Help::Whole(format!(
            "give the variant `{variant}` a payload, as `{variant}({variant})` with \
             `pub struct {variant};`, and implement `{trait_name}` for `{variant}`, or dispatch the \
             enum with `#[derive_dispatch]`; an impl for `Nil` conflicts with the macro's blanket \
             impl"
        ))]
    }

    fn shared_lead(&self, cause: &FieldlessVariant) -> Option<Grouped> {
        Some(fieldless_variant_lead(&cause.trait_name, &cause.variant))
    }
}
