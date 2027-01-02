//! The groups of helps and headlines that causes in a struct's field share, each with its wording.

use cargo_cgp_cause::{Group, Grouped, capped_list};
use cargo_cgp_phrase::quoted_list;

/// The fields to add to the struct `owner`.
pub fn add_fields_group(owner: &str) -> Group {
    Group::new("add-fields", owner)
}

/// Add the missing field `field` to the struct `owner`.
pub fn add_field_help(owner: &str, field: &str) -> Grouped {
    Grouped {
        group: add_fields_group(owner),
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
        group: Group::new("derive-has-field", owner),
        item: None,
        word: |group, _| format!("add `#[derive(HasField)]` to `{}`", group.owner),
    }
}

/// The field `name` that the struct `owner` lacks.
pub fn missing_field_lead(owner: &str, name: &str) -> Grouped {
    Grouped {
        group: Group::new("missing-fields", owner),
        item: Some(name.to_owned()),
        word: |group, names| format!("missing fields {} on `{}`", capped_list(names), group.owner),
    }
}
