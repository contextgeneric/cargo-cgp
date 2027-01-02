//! The groups of helps and headlines that causes in a context's wiring or a provider's table share,
//! each with its wording.

use std::collections::HashSet;

use cargo_cgp_cause::{Group, Grouped, capped_list};
use cargo_cgp_phrase::quoted_list;

use crate::TypeStatement;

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

/// Write `statement` in the wiring of the context `owner`. The items of the group are the texts
/// that the program has to write: each path to import, and each `type` statement.
///
/// Two paths that end in one name cannot both be imported under it. The program then has to rename
/// an import, so the help does not write the statements. In each form, the help says that a
/// statement stands before the entries, since the macro refuses one after them.
pub fn bind_helps(owner: &str, statement: &TypeStatement) -> Vec<Grouped> {
    let written = format!("type {} = ..;", statement.key);
    let items = statement.import.clone().into_iter().chain([written]);
    items
        .map(|item| Grouped {
            group: Group::new("bind", owner),
            item: Some(item),
            word: |group, items| {
                // No path holds a space, so the keyword tells a statement from an import.
                let (statements, imports): (Vec<String>, Vec<String>) = items
                    .iter()
                    .cloned()
                    .partition(|item| item.starts_with("type "));
                let place = format!("in the wiring of `{}`, before its entries", group.owner);
                let (statements, paths) = (quoted_list(&statements), quoted_list(&imports));
                if imports.is_empty() {
                    format!("write {statements} {place}")
                } else if end_in_one_name(&imports) {
                    format!(
                        "import {paths} under different names, and write a `type` statement for \
                         each type {place}"
                    )
                } else {
                    format!("import {paths}, and write {statements} {place}")
                }
            },
        })
        .collect()
}

/// Whether two of `paths` end in one name.
fn end_in_one_name(paths: &[String]) -> bool {
    let mut names = HashSet::new();
    paths
        .iter()
        .any(|path| !names.insert(path.rsplit("::").next()))
}

/// The abstract type `name` that the context `owner` does not bind.
pub fn unbound_type_lead(owner: &str, name: &str) -> Grouped {
    Grouped {
        group: Group::new("unbound-types", owner),
        item: Some(name.to_owned()),
        word: |group, names| {
            format!(
                "the abstract types {} are not bound on `{}`",
                capped_list(names),
                group.owner
            )
        },
    }
}

/// The abstract type `name` that the table of the provider `table` does not bind.
pub fn unbound_entry_lead(table: &str, name: &str) -> Grouped {
    Grouped {
        group: Group::new("unbound-entries", table),
        item: Some(name.to_owned()),
        word: |group, names| {
            format!(
                "the abstract types {} are not bound in provider `{}`",
                capped_list(names),
                group.owner
            )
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
