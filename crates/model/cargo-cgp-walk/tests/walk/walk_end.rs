//! How the ends of two branches join.

use cargo_cgp_walk::WalkEnd;
use cargo_cgp_wiring_overflow::WiringOverflow;

/// A cut because the lookup grows, told apart from another one by its first larger requirement.
fn growing(larger: &str) -> WalkEnd {
    WalkEnd::Cut(WiringOverflow::Growing {
        larger: Some(larger.to_owned()),
        growing: None,
    })
}

// Property: the postcondition of `joined_with`, for every pair of kinds in either order.
#[test]
fn the_end_that_explains_more_wins() {
    let cycle = WalkEnd::Cut(WiringOverflow::Cycle { closing: None });
    // From the one that gives way to every other to the one that wins over every other.
    let ends = [WalkEnd::Complete, WalkEnd::GivenUp, growing("A"), cycle];
    for (at, end) in ends.iter().enumerate() {
        for (later_at, later) in ends.iter().enumerate() {
            let joined = end.clone().joined_with(later.clone());
            assert_eq!(joined, ends[at.max(later_at)], "{end:?}, then {later:?}");
        }
    }
    assert_eq!(growing("A").joined_with(growing("B")), growing("A"));
}
