//! Tests for the macro that a path names.

use cargo_cgp_macro_names::invokes_macro;

// Property: for all paths p and names n, `invokes_macro(p, n)` holds exactly when the last segment
//   of p is n (its doc).
#[test]
fn a_macro_is_named_by_the_last_segment_of_its_path() {
    // A bare call, and a call written by its path.
    assert!(invokes_macro("check_components", "check_components"));
    assert!(invokes_macro(
        "cgp::prelude::delegate_and_check_components",
        "delegate_and_check_components"
    ));
    // A macro whose name only ends the same way is another macro, as is a path the name only ends.
    assert!(!invokes_macro("table_check_components", "check_components"));
    assert!(!invokes_macro(
        "delegate_and_check_components",
        "check_components"
    ));
    assert!(!invokes_macro(
        "my::table_check_components",
        "check_components"
    ));
}
