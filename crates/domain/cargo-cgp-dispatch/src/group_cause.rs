//! Stating the causes in the payload of a dispatched variant together.

use cargo_cgp_cause::{CauseGrouper, CauseGrouperComponent, Grouped};
use cgp::prelude::*;

use crate::groups::{fieldless_variant_lead, payload_lead};
use crate::{FieldlessVariant, PayloadWithoutTrait};

/// States a payload without the dispatched trait with the others that lack it.
#[cgp_impl(new GroupPayloadWithoutTrait)]
impl CauseGrouper<PayloadWithoutTrait> {
    fn shared_lead(&self, cause: &PayloadWithoutTrait) -> Option<Grouped> {
        Some(payload_lead(&cause.trait_name, &cause.payload))
    }
}

/// States a fieldless variant under a dispatch walk with the others of the same trait.
#[cgp_impl(new GroupFieldlessVariant)]
impl CauseGrouper<FieldlessVariant> {
    fn shared_lead(&self, cause: &FieldlessVariant) -> Option<Grouped> {
        Some(fieldless_variant_lead(&cause.trait_name, &cause.variant))
    }
}
