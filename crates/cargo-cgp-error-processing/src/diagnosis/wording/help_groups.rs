//! The groups that share a fix, each with the wording of its help.

use cargo_cgp_cause::{Group, Grouped};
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
