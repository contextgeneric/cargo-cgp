//! The shape of an ordinary unmet bound, decided over the facts the driver reads.
//!
//! The specification is `bound_leaf_shape`'s postcondition. The domain is an optional dispatch step
//! whose payload is a type or `Nil`, so the property is checked over every combination.

use cargo_cgp_error_processing::{
    BoundLeafFacts, BoundLeafShape, DispatchPayload, DispatchStep, bound_leaf_shape,
};

/// Every combination of the facts: no dispatch step, and a step to each of two variants with each
/// kind of payload.
fn all_bound_leaf_facts() -> Vec<BoundLeafFacts> {
    let mut facts = vec![BoundLeafFacts {
        dispatch_step: None,
    }];
    for variant in ["Square", "Empty"] {
        for payload in [DispatchPayload::Type, DispatchPayload::Nil] {
            facts.push(BoundLeafFacts {
                dispatch_step: Some(DispatchStep {
                    variant: variant.to_owned(),
                    payload,
                }),
            });
        }
    }
    facts
}

/// The shape the postcondition gives `facts`, written apart from the code.
fn expected_shape(facts: &BoundLeafFacts) -> BoundLeafShape {
    match &facts.dispatch_step {
        None => BoundLeafShape::Ordinary,
        Some(step) if step.payload == DispatchPayload::Nil => BoundLeafShape::FieldlessVariant {
            variant: step.variant.clone(),
        },
        Some(step) => BoundLeafShape::PayloadWithoutTrait {
            variant: step.variant.clone(),
        },
    }
}

// Property: the postcondition of bound_leaf_shape.
#[test]
fn bound_leaf_shape_follows_the_postcondition_for_every_fact_combination() {
    for facts in all_bound_leaf_facts() {
        let expected = expected_shape(&facts);
        assert_eq!(
            bound_leaf_shape(facts.clone()),
            expected,
            "shape for {facts:?}"
        );
    }
}
