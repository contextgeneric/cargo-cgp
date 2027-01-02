//! How the ends of two branches join, and what an end says of an overflow.

use cargo_cgp_walk::{SubResult, WalkEnd};
use cargo_cgp_wiring_overflow::{OverflowReason, WiringOverflow};

use crate::walk::fact_cx::TestFactCx;
use crate::walk::shop::field;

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

// Property: the postcondition of `overflow_reason`, for every end, with a branch at an unresolved
//   type and without, and with a cause and without.
#[test]
fn an_overflow_follows_from_an_error_only_without_another_reason() {
    let cycle = WiringOverflow::Cycle { closing: None };
    let larger = WiringOverflow::Growing {
        larger: Some("A".to_owned()),
        growing: None,
    };
    let node = field("name");
    for unresolved in [false, true] {
        for has_cause in [false, true] {
            let reason = |end: WalkEnd| {
                let found = if has_cause {
                    SubResult::<TestFactCx>::cause(Vec::new(), "a cause".to_owned(), "T", &[node])
                } else {
                    SubResult::<TestFactCx>::empty(node)
                };
                let found = SubResult::<TestFactCx> {
                    end,
                    unresolved,
                    ..found
                };
                found.overflow_reason()
            };
            let case = format!("unresolved: {unresolved}, a cause: {has_cause}");
            for cut in [&cycle, &larger] {
                let never = Some(OverflowReason::NeverResolves(cut.clone()));
                assert_eq!(reason(WalkEnd::Cut(cut.clone())), never, "{case}");
            }
            assert_eq!(reason(WalkEnd::GivenUp), None, "{case}");
            let follows = (unresolved && !has_cause).then_some(OverflowReason::FollowsFromError);
            assert_eq!(reason(WalkEnd::Complete), follows, "{case}");
        }
    }
}
