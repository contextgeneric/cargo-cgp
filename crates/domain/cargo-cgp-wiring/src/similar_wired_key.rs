//! Deciding which key of a table a missing key is a likely slip of.

use cargo_cgp_facts::{
    CanDescribeKey, CanListWiringEntries, HasTyType, HasWiringEntryType, WiringEntry,
};
use cargo_cgp_similar::similar_key;
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

/// The key among the entries of `table` that `target`, a component's name or an `@`-path, is a
/// likely slip of, such as `@App.GreeterComponent` for `@app.GreeterComponent`. The key reads as
/// its entry wrote it.
///
/// Postcondition: the key is the first, in the order of the entries, that is a component's or a
/// path and that [`similar_key`] takes. A type's key and an entry for every key are never one.
///
/// Precondition: that of [`CanDescribeKey`], which prints the keys.
#[cgp_fn(CanFindSimilarWiredKey)]
#[uses(CanListWiringEntries, CanDescribeKey)]
#[use_type(HasTyType.Ty, HasWiringEntryType.{open WiringEntry})]
pub fn similar_wired_key(&self, table: Ty, target: &str) -> Option<String> {
    let keys: Vec<String> = self
        .wiring_entries(table)
        .iter()
        .filter_map(
            |entry: &WiringEntry| match self.describe_key(entry.key, entry.impl_did)? {
                WiringKey::Component(name) => Some(name),
                WiringKey::Path(path) => Some(path),
                WiringKey::Type(_) | WiringKey::Blanket(_) => None,
            },
        )
        .collect();
    similar_key(target, keys.iter().map(String::as_str)).map(str::to_owned)
}
