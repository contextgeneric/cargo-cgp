//! The cause that a payload without a dispatched trait is, over a program given as lists.

use cargo_cgp_dispatch::{
    CanNamePayloadCause as _, DispatchLeaf, FieldlessVariant, PayloadFix, PayloadWithoutTrait,
};

use super::fact_cx::TestTy::{self, Named, Variants};
use super::fact_cx::{TestBound, TestFactCx, bound};

/// The enum that the walk dispatches.
const SHAPE: TestTy = Named("Shape");

/// A program where `Walk` dispatches `HasArea` over the enum `Shape`, whose variant `Square` holds
/// a payload, and which defines `Square` itself.
fn program() -> TestFactCx {
    TestFactCx {
        walks: vec!["Walk"],
        auto_dispatched: vec!["HasArea"],
        local: vec!["Square"],
        variants: vec![("Shape", "Square"), ("Shape", "Empty"), ("Color", "Red")],
        ..TestFactCx::default()
    }
}

/// The step of the walk at `variant`, which holds `payload`.
fn step(variant: &'static str, payload: &'static str) -> TestBound {
    bound(Variants(variant, payload), "Walk")
}

/// The cause of `HasArea` on `payload` below the step at `Square`, for a failure about `context`.
fn cause(cx: &TestFactCx, payload: &'static str, context: TestTy) -> Option<DispatchLeaf> {
    let unmet = bound(Named(payload), "HasArea");
    cx.payload_cause(unmet, context, Some(step("Square", payload)))
}

/// The cause that `payload` of `Square` lacks `HasArea`.
fn lacks(payload: &str, owner: Option<&str>, local: bool) -> Option<DispatchLeaf> {
    Some(DispatchLeaf::PayloadWithoutTrait(PayloadWithoutTrait {
        payload: payload.to_owned(),
        variant: "Square".to_owned(),
        trait_name: "HasArea".to_owned(),
        owner: owner.map(str::to_owned),
        fix: PayloadFix { local },
    }))
}

// Property: a payload without the trait is named with its variant and the trait, and with whether
//   the program can implement the trait for it.
#[test]
fn a_payload_without_the_trait_is_named() {
    let cx = program();
    for (payload, local) in [("Square", true), ("String", false)] {
        let expected = lacks(payload, Some("Shape"), local);
        assert_eq!(cause(&cx, payload, SHAPE), expected, "`{payload}`");
    }
}

// Property: the enum is named only where the context declares the variant.
#[test]
fn only_an_enum_with_the_variant_is_named() {
    let cx = program();
    for context in ["App", "Color"] {
        let found = cause(&cx, "Square", Named(context));
        assert_eq!(found, lacks("Square", None, true), "about `{context}`");
    }
}

// Property: a variant whose payload is `Nil` is a fieldless one, which names the enum by the same
//   rule.
#[test]
fn a_variant_without_a_field_is_a_fieldless_one() {
    let cx = program();
    for (context, owner) in [(SHAPE, Some("Shape")), (Named("App"), None)] {
        let expected = DispatchLeaf::FieldlessVariant(FieldlessVariant {
            variant: "Empty".to_owned(),
            trait_name: "HasArea".to_owned(),
            owner: owner.map(str::to_owned),
        });
        let above = step("Empty", "Nil");
        let found = cx.payload_cause(bound(Named("Nil"), "HasArea"), context, Some(above));
        assert_eq!(found, Some(expected), "about {context:?}");
    }
}

// Property: a payload with an impl of its own has another cause, and an impl of another trait or
//   for another type changes nothing.
#[test]
fn a_payload_with_an_impl_of_its_own_is_passed_on() {
    let mut cx = program();
    cx.impls = vec![("HasPlace", "Square"), ("HasArea", "Circle")];
    let named = lacks("Square", Some("Shape"), true);
    assert_eq!(cause(&cx, "Square", SHAPE), named);
    cx.impls.push(("HasArea", "Square"));
    assert_eq!(cause(&cx, "Square", SHAPE), None);
}

// Property: a bound that no step asks for has no cause here: one without an obligation above it,
//   below another trait or on a type without variants, on another type than the payload, and of a
//   trait that is not dispatched.
#[test]
fn a_bound_that_no_step_asks_for_is_passed_on() {
    let cx = program();
    let area = bound(Named("Square"), "HasArea");
    let above = step("Square", "Square");
    assert!(cx.payload_cause(area, SHAPE, Some(above)).is_some());
    let no_walk = bound(Variants("Square", "Square"), "HasPlace");
    let no_variants = bound(Named("Square"), "Walk");
    let another = bound(Named("String"), "HasArea");
    let not_dispatched = bound(Named("Square"), "HasPlace");
    for (unmet, parent) in [
        (area, None),
        (area, Some(no_walk)),
        (area, Some(no_variants)),
        (another, Some(above)),
        (not_dispatched, Some(above)),
    ] {
        let found = cx.payload_cause(unmet, SHAPE, parent);
        assert_eq!(found, None, "{unmet:?} below {parent:?}");
    }
}
