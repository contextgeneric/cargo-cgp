//! The groups of causes that one headline states, each with its wording.

use cargo_cgp_cause::{Group, Grouped, capped_list};

/// The field `name` that the struct `owner` lacks.
pub fn missing_field_lead(owner: &str, name: &str) -> Grouped {
    Grouped {
        group: Group::new("missing-fields", owner),
        item: Some(name.to_owned()),
        word: |group, names| format!("missing fields {} on `{}`", capped_list(names), group.owner),
    }
}

/// The component or path `key` that the context `owner` does not wire.
pub fn missing_wiring_lead(owner: &str, key: &str) -> Grouped {
    Grouped {
        group: Group::new("missing-wiring", owner),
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
        group: Group::new("missing-entries", table),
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
        group: Group::new("data-traits", owner),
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
