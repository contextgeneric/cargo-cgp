//! The rustc phrasing of an unmet `Copy` bound.

use cargo_cgp_getters::is_copy_bound_text;

// Property: `is_copy_bound_text` holds for an unmet `Copy` bound's message, and not for another
//   bound's or a bound whose trait only ends in `Copy` (its doc).
#[test]
fn copy_bound_signal_matches_only_a_copy_bound() {
    assert!(is_copy_bound_text(
        "the trait bound `String: Copy` is not satisfied"
    ));
    assert!(!is_copy_bound_text(
        "the trait bound `String: Clone` is not satisfied"
    ));
    assert!(!is_copy_bound_text(
        "the trait bound `String: MyCopy` is not satisfied"
    ));
}
