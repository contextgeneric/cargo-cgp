//! The groups that share a fix, each with the wording of its help.

use crate::diagnosis::wording::{Group, Grouped, quoted_list};

/// Add the missing field `field` to the struct `owner`.
pub fn add_field_help(owner: &str, field: &str) -> Grouped {
    Grouped {
        group: Group {
            kind: "add-fields",
            owner: owner.to_owned(),
            detail: None,
        },
        item: Some(field.to_owned()),
        word: |group, fields| {
            let noun = if fields.len() == 1 { "field" } else { "fields" };
            format!(
                "add the {noun} {} to `{}`",
                quoted_list(fields),
                group.owner
            )
        },
    }
}

/// Derive `HasField` on the struct `owner`, which carries the fields.
pub fn derive_has_field_help(owner: &str) -> Grouped {
    Grouped {
        group: Group {
            kind: "derive-has-field",
            owner: owner.to_owned(),
            detail: None,
        },
        item: None,
        word: |group, _| format!("add `#[derive(HasField)]` to `{}`", group.owner),
    }
}

/// Wire the component or path `key` on the context `owner`.
pub fn wire_help(owner: &str, key: &str) -> Grouped {
    Grouped {
        group: Group {
            kind: "wire",
            owner: owner.to_owned(),
            detail: None,
        },
        item: Some(key.to_owned()),
        word: |group, keys| {
            let provider = if keys.len() == 1 {
                "a provider"
            } else {
                "providers"
            };
            format!(
                "wire {} to {provider} in the wiring of `{}`",
                quoted_list(keys),
                group.owner
            )
        },
    }
}

/// Add an entry for `key` to the table of the provider `table`.
pub fn add_entry_help(table: &str, key: &str) -> Grouped {
    Grouped {
        group: Group {
            kind: "add-entries",
            owner: table.to_owned(),
            detail: None,
        },
        item: Some(key.to_owned()),
        word: |group, keys| {
            let entry = if keys.len() == 1 {
                "an entry"
            } else {
                "entries"
            };
            format!("add {entry} for {} to `{}`", quoted_list(keys), group.owner)
        },
    }
}

/// Add the data derive `derive`, such as `HasFields`, to the struct or enum `owner`.
pub fn derive_data_help(owner: &str, derive: &str) -> Grouped {
    Grouped {
        group: Group {
            kind: "derive-data",
            owner: owner.to_owned(),
            detail: None,
        },
        item: Some(derive.to_owned()),
        word: |group, derives| {
            format!(
                "add `#[derive({})]` to `{}`",
                derives.join(", "),
                group.owner
            )
        },
    }
}

/// Implement the `#[cgp_auto_dispatch]` trait `trait_name` for `payload`, the payload of a variant
/// of `owner_enum`, which is named when it is known.
pub fn implement_for_payload_help(
    trait_name: &str,
    owner_enum: Option<&str>,
    payload: &str,
) -> Grouped {
    Grouped {
        group: Group {
            kind: "implement-for-payloads",
            owner: trait_name.to_owned(),
            detail: owner_enum.map(str::to_owned),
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
