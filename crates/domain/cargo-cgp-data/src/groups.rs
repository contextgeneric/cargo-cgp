//! The groups of helps and headlines that causes in extensible data share, each with its wording.

use cargo_cgp_cause::{Group, Grouped, capped_list};

/// Add the data derive `derive`, such as `HasFields`, to the struct or enum `owner`.
pub fn derive_data_help(owner: &str, derive: &str) -> Grouped {
    Grouped {
        group: Group::new("derive-data", owner),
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
