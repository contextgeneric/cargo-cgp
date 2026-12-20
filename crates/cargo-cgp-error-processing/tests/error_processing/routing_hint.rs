//! The statement a context's wiring lacks when no lookup reaches the entries it wires for a
//! component, decided over the facts the driver reads.
//!
//! The specification is `routing_hint`'s postcondition. The domain is two booleans and four
//! kinds of join, so the property is checked over every combination.

use cargo_cgp_error_processing::{
    JoinedNamespace, RoutingFacts, RoutingHint, is_under_path, routing_hint,
};

const BOOLS: [bool; 2] = [false, true];

/// The joins the facts can hold.
fn all_joins() -> Vec<JoinedNamespace> {
    vec![
        JoinedNamespace::Nothing,
        JoinedNamespace::Routing,
        JoinedNamespace::NotRouting("AppNamespace".to_owned()),
        JoinedNamespace::OtherBlanket,
    ]
}

/// The hint the postcondition gives, written apart from the code.
fn expected_hint(facts: &RoutingFacts) -> Option<RoutingHint> {
    match (
        &facts.joined,
        facts.under_registered_path,
        facts.under_marker,
    ) {
        (JoinedNamespace::Nothing, true, _) => Some(RoutingHint::JoinNamespace),
        (JoinedNamespace::NotRouting(namespace), true, _) => Some(RoutingHint::InheritNamespace {
            namespace: namespace.clone(),
        }),
        (JoinedNamespace::Nothing, false, true) => Some(RoutingHint::Open),
        _ => None,
    }
}

// Property: the postcondition of routing_hint.
#[test]
fn routing_hint_follows_the_postcondition_for_every_fact_combination() {
    for under_registered_path in BOOLS {
        for under_marker in BOOLS {
            for joined in all_joins() {
                let facts = RoutingFacts {
                    under_registered_path,
                    joined,
                    under_marker,
                };
                assert_eq!(
                    routing_hint(facts.clone()),
                    expected_hint(&facts),
                    "hint for {facts:?}"
                );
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
