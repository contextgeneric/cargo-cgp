//! The groups of helps and headlines that causes in a context's wiring or a provider's table share,
//! each with its wording.

use cargo_cgp_cause::{Group, Grouped, capped_list};
use cargo_cgp_phrase::quoted_list;

/// Wire the component or path `key` on the context `owner`.
pub fn wire_help(owner: &str, key: &str) -> Grouped {
    Grouped {
        group: Group::new("wire", owner),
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
        group: Group::new("add-entries", table),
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
