//! The items that a merged headline names, cut off where the list would grow too long.

use cargo_cgp_phrase::quoted_list;

/// The most items a merged headline names before it counts the rest.
pub const MERGED_CAUSE_NAMES: usize = 3;

/// A [`quoted_list`](fn@quoted_list) of `items`, or its first [`MERGED_CAUSE_NAMES`] items and a
/// count of the rest when the list is longer. A list one item past the cap is named in full, since
/// its count would take as much room as the item.
pub fn capped_list(items: &[String]) -> String {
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
