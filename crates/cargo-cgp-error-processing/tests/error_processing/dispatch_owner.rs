//! The owner of a dispatched variant's associated type, decided over the facts the driver reads.
//!
//! The specifications are the postconditions of `dispatch_mismatch_shape` and `wiring_hop`. Each
//! domain is a few booleans, so each property is checked over every combination.

use cargo_cgp_bounds::DispatchMismatchOwner;
use cargo_cgp_error_processing::{
    DispatchMismatchFacts, DispatchMismatchShape, WiringHop, WiringHopFacts,
    dispatch_mismatch_shape, wiring_hop,
};

const BOOLS: [bool; 2] = [false, true];

/// The shape the postcondition gives `facts`, written apart from the code.
fn expected_shape(facts: DispatchMismatchFacts) -> DispatchMismatchShape {
    if facts.provider_trait {
        if facts.on_use_context {
            DispatchMismatchShape::SearchWiring
        } else {
            DispatchMismatchShape::Owner(DispatchMismatchOwner::Provider)
        }
    } else if facts.auto_dispatch_trait {
        DispatchMismatchShape::Owner(DispatchMismatchOwner::PayloadImpl)
    } else {
        DispatchMismatchShape::FromEnum
    }
}

// Property: the postcondition of dispatch_mismatch_shape.
#[test]
fn dispatch_mismatch_shape_follows_the_postcondition_for_every_fact_combination() {
    for provider_trait in BOOLS {
        for auto_dispatch_trait in BOOLS {
            for on_use_context in BOOLS {
                let facts = DispatchMismatchFacts {
                    provider_trait,
                    auto_dispatch_trait,
                    on_use_context,
                };
                assert_eq!(
                    dispatch_mismatch_shape(facts),
                    expected_shape(facts),
                    "shape for {facts:?}"
                );
            }
        }
    }
}

/// The hop the postcondition gives `facts`, written apart from the code.
fn expected_hop(facts: WiringHopFacts) -> WiringHop {
    let found = |owner| facts.own_impl.then_some(WiringHop::Found(owner));
    let payload = (facts.consumer_hop && facts.on_context)
        .then(|| found(DispatchMismatchOwner::PayloadImpl))
        .flatten();
    let provider = (facts.provider_hop && !facts.on_context)
        .then(|| found(DispatchMismatchOwner::Provider))
        .flatten();
    payload.or(provider).unwrap_or(WiringHop::Continue)
}

// Property: the postcondition of wiring_hop.
#[test]
fn wiring_hop_follows_the_postcondition_for_every_fact_combination() {
    for consumer_hop in BOOLS {
        for provider_hop in BOOLS {
            for on_context in BOOLS {
                for own_impl in BOOLS {
                    let facts = WiringHopFacts {
                        consumer_hop,
                        provider_hop,
                        on_context,
                        own_impl,
                    };
                    assert_eq!(wiring_hop(facts), expected_hop(facts), "hop for {facts:?}");
                }
            }
        }
    }
}
