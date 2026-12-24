//! The shape of an ordinary unmet bound, decided over the facts the driver reads.
//!
//! The specification is `bound_leaf_shape`'s postcondition. The domain is an optional dispatch step
//! whose payload is a type or `Nil`, and whether an error kind sits under a raiser, so the property
//! is checked over every combination.

use cargo_cgp_dispatch::{DispatchPayload, DispatchStep};
use cargo_cgp_error_processing::{BoundLeafFacts, BoundLeafShape, bound_leaf_shape};

/// Every combination of the facts: no dispatch step, and a step to each of two variants with each
/// kind of payload, each with and without an error kind under a raiser.
fn all_bound_leaf_facts() -> Vec<BoundLeafFacts> {
    let mut steps = vec![None];
    for variant in ["Square", "Empty"] {
        for payload in [DispatchPayload::Type, DispatchPayload::Nil] {
            steps.push(Some(DispatchStep {
                variant: variant.to_owned(),
                payload,
            }));
        }
    }
    let mut facts = Vec::new();
    for dispatch_step in steps {
        for error_kind_under_raiser in [false, true] {
            facts.push(BoundLeafFacts {
                dispatch_step: dispatch_step.clone(),
                error_kind_under_raiser,
            });
        }
    }
    facts
}

/// The shape the postcondition gives `facts`, written apart from the code.
fn expected_shape(facts: &BoundLeafFacts) -> BoundLeafShape {
    match &facts.dispatch_step {
        None if facts.error_kind_under_raiser => BoundLeafShape::SourceWithoutErrorKind,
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
