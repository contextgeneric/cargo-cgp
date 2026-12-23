//! The groups of causes that one headline states, each with its wording.

use crate::diagnosis::wording::{Group, Grouped, quoted_list};

/// The most items a merged headline names before it counts the rest.
pub const MERGED_CAUSE_NAMES: usize = 3;

/// The field `name` that the struct `owner` lacks.
pub fn missing_field_lead(owner: &str, name: &str) -> Grouped {
    Grouped {
        group: Group {
            kind: "missing-fields",
            owner: owner.to_owned(),
            detail: None,
        },
        item: Some(name.to_owned()),
        word: |group, names| format!("missing fields {} on `{}`", capped_list(names), group.owner),
    }
}

/// The component or path `key` that the context `owner` does not wire.
pub fn missing_wiring_lead(owner: &str, key: &str) -> Grouped {
    Grouped {
        group: Group {
            kind: "missing-wiring",
            owner: owner.to_owned(),
            detail: None,
        },
        item: Some(key.to_owned()),
        word: |group, keys| {
            format!(
                "missing wiring for {} on `{}`",
                capped_list(keys),
                group.owner
            )
        },
    }
}

/// The entry for `key` that the table of the provider `table` lacks.
pub fn missing_entry_lead(table: &str, key: &str) -> Grouped {
    Grouped {
        group: Group {
            kind: "missing-entries",
            owner: table.to_owned(),
            detail: None,
        },
        item: Some(key.to_owned()),
        word: |group, keys| {
            format!(
                "missing entries for {} in provider `{}`",
                capped_list(keys),
                group.owner
            )
        },
    }
}

/// The data trait `trait_name` that the type `owner` does not implement.
pub fn data_trait_lead(owner: &str, trait_name: &str) -> Grouped {
    Grouped {
        group: Group {
            kind: "data-traits",
            owner: owner.to_owned(),
            detail: None,
        },
        item: Some(trait_name.to_owned()),
        word: |group, traits| {
            format!(
                "`{}` does not implement {}",
                group.owner,
                capped_list(traits)
            )
        },
    }
}

/// The dispatched payload `payload` that does not implement `trait_name`.
pub fn payload_lead(trait_name: &str, payload: &str) -> Grouped {
    Grouped {
        group: Group {
            kind: "payloads",
            owner: trait_name.to_owned(),
            detail: None,
        },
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
        group: Group {
            kind: "fieldless-variants",
            owner: trait_name.to_owned(),
            detail: None,
        },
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

/// A [`quoted_list`](fn@quoted_list) of `items`, or its first [`MERGED_CAUSE_NAMES`] items and a
/// count of the rest when the list is longer. A list one item past the cap is named in full, since
/// its count would take as much room as the item.
fn capped_list(items: &[String]) -> String {
    if items.len() <= MERGED_CAUSE_NAMES + 1 {
        return quoted_list(items);
    }
    let named: Vec<String> = items[..MERGED_CAUSE_NAMES]
        .iter()
        .map(|item| format!("`{item}`"))
        .collect();
    format!(
        "{}, and {} more",
        named.join(", "),
        items.len() - MERGED_CAUSE_NAMES
    )
}
