//! The groups of helps and headlines that causes in the payload of a dispatched variant share, each
//! with its wording.

use cargo_cgp_cause::{Group, Grouped, capped_list};
use cargo_cgp_phrase::quoted_list;

/// Implement the `#[cgp_auto_dispatch]` trait `trait_name` for `payload`, the payload of a variant
/// of `owner_enum`, which is named when it is known.
pub fn implement_for_payload_help(
    trait_name: &str,
    owner_enum: Option<&str>,
    payload: &str,
) -> Grouped {
    Grouped {
        group: Group {
            detail: owner_enum.map(str::to_owned),
            ..Group::new("implement-for-payloads", trait_name)
        },
        item: Some(payload.to_owned()),
        word: |group, payloads| {
            let enum_name = match &group.detail {
                Some(name) => format!("`{name}`"),
                None => "the enum".to_owned(),
            };
            format!(
                "implement `{}` for {}: `#[cgp_auto_dispatch]` implements it for {enum_name} by \
                 calling each variant's payload",
                group.owner,
                quoted_list(payloads)
            )
        },
    }
}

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
