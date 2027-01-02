//! Tests for the list of items that a merged headline names.

use cargo_cgp_cause::{MERGED_CAUSE_NAMES, capped_list};

// Property: for all lists, up to one item past `MERGED_CAUSE_NAMES` each item is named, and a
//   longer list names its first `MERGED_CAUSE_NAMES` items and counts the rest (`capped_list`'s
//   doc).
#[test]
fn a_list_two_past_the_cap_counts_the_rest() {
    let list = |count: usize| {
        let items: Vec<String> = (1..=count).map(|item| format!("f{item}")).collect();
        capped_list(&items)
    };
    assert_eq!(MERGED_CAUSE_NAMES, 3);
    assert_eq!(list(1), "`f1`");
    assert_eq!(list(3), "`f1`, `f2`, and `f3`");
    assert_eq!(list(4), "`f1`, `f2`, `f3`, and `f4`");
    assert_eq!(list(5), "`f1`, `f2`, `f3`, and 2 more");
}
