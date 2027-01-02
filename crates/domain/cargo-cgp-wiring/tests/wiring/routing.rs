//! The statement a context's wiring lacks when no lookup reaches the entries it wires for a
//! component, decided over facts of the compiler.
//!
//! The specification is `routing_hint`'s postcondition. The domain is a boolean for each fact, so
//! the property is checked over every combination.

use cargo_cgp_wiring::{RoutingFacts, RoutingHint, is_under_path, routing_hint};

const BOOLS: [bool; 2] = [false, true];

/// The hint the postcondition gives, written apart from the code.
fn expected_hint(facts: RoutingFacts) -> Option<RoutingHint> {
    let can_join = !facts.binds_registered_key;
    match (
        facts.joins_nothing,
        facts.under_registered_path && can_join,
        facts.under_marker,
    ) {
        (true, true, _) => Some(RoutingHint::JoinNamespace),
        (true, false, true) => Some(RoutingHint::Open),
        _ => None,
    }
}

// Property: the postcondition of routing_hint.
#[test]
fn routing_hint_follows_the_postcondition_for_every_fact_combination() {
    for under_registered_path in BOOLS {
        for under_marker in BOOLS {
            for joins_nothing in BOOLS {
                for binds_registered_key in BOOLS {
                    let facts = RoutingFacts {
                        under_registered_path,
                        under_marker,
                        joins_nothing,
                        binds_registered_key,
                    };
                    assert_eq!(
                        routing_hint(facts),
                        expected_hint(facts),
                        "hint for {facts:?}"
                    );
                }
            }
        }
    }
}

// Property: for all entries e and paths p, is_under_path(e, p) holds exactly when the shorter
// one's segments start the longer one's.
#[test]
fn is_under_path_holds_for_a_prefix_either_way_and_no_other_path() {
    let cases = [
        (
            "@cgp.core.log.filter",
            "@cgp.core.log.filter.LogFilterComponent",
            true,
        ),
        (
            "@cgp.core.log.filter.LogFilterComponent",
            "@cgp.core.log.filter.LogFilterComponent",
            true,
        ),
        (
            "@ErrorRaiserComponent.String",
            "@ErrorRaiserComponent",
            true,
        ),
        (
            "@cgp.core.log.logger",
            "@cgp.core.log.filter.LogFilterComponent",
            false,
        ),
        // A segment's prefix is no segment of the path.
        (
            "@cgp.core.lo",
            "@cgp.core.log.filter.LogFilterComponent",
            false,
        ),
        (
            "@ErrorWrapperComponent.String",
            "@ErrorRaiserComponent",
            false,
        ),
    ];
    for (entry, path, expected) in cases {
        assert_eq!(is_under_path(entry, path), expected, "{entry} under {path}");
    }
}
