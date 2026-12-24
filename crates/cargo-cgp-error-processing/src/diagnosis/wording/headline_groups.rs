//! The groups of causes that one headline states, each with its wording.

use cargo_cgp_cause::{Group, Grouped, capped_list};

/// The dispatched payload `payload` that does not implement `trait_name`.
pub fn payload_lead(trait_name: &str, payload: &str) -> Grouped {
    Grouped {
        group: Group::new("payloads", trait_name),
        item: Some(payload.to_owned()),
        word: |group, payloads| {
            format!(
                "the payloads {} do not implement `{}`",
                capped_list(payloads),
                group.owner
            )
        },
    }
}

/// The fieldless variant `variant`, which has no payload that implements `trait_name`.
pub fn fieldless_variant_lead(trait_name: &str, variant: &str) -> Grouped {
    Grouped {
        group: Group::new("fieldless-variants", trait_name),
        item: Some(variant.to_owned()),
        word: |group, variants| {
            format!(
                "the fieldless variants {} have no payload that implements `{}`",
                capped_list(variants),
                group.owner
            )
        },
    }
}
