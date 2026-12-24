//! The cause that an ordinary bound is, over a program given as lists.

use cargo_cgp_bounds::{Bound, BoundHint, CanDecideDynBoundHint as _, CanNameOrdinaryBound as _};
use cargo_cgp_partial::{PartialKind, PartialValue};

use super::fact_cx::TestTy::{self, Builder, Named, UseDyn};
use super::fact_cx::{TestBound, TestFactCx};

/// A program with the component of `Greeter`, whose dyn trait is `DynGreeter`. Any other trait that
/// a test names, such as `Waver`, has no consumer trait.
fn program() -> TestFactCx {
    TestFactCx {
        dyn_traits: vec!["DynGreeter"],
        components: vec![("Greeter", "CanGreet")],
        ..TestFactCx::default()
    }
}

fn bound(ty: TestTy, trait_name: &'static str, arg: TestTy) -> TestBound {
    TestBound {
        ty,
        trait_name,
        arg: Some(arg),
    }
}

/// The bound on the field's value that the impl of a `UseDyn` component has for `App`.
const ON_VALUE: TestBound = TestBound {
    ty: Named("Ada"),
    trait_name: "DynGreeter",
    arg: Some(Named("App")),
};

const BY_NAME: TestTy = UseDyn(Some("greeter"));

// Property: the hint names the field of the tag, the dyn trait with its arguments, and the
//   component's consumer trait.
#[test]
fn a_named_field_must_hold_the_dyn_trait() {
    let parent = bound(BY_NAME, "Greeter", Named("App"));
    let hint = BoundHint::DynField {
        field: "greeter".to_owned(),
        dyn_trait: "DynGreeter<App>".to_owned(),
        consumer: "CanGreet".to_owned(),
    };
    assert_eq!(program().dyn_bound_hint(ON_VALUE, Some(parent)), Some(hint));
}

// Property: on a partial value, the hint is the value itself, also where the field or the
//   component's consumer trait has no name to give.
#[test]
fn a_partial_context_supports_no_dyn_provider() {
    let hint = BoundHint::DynOnPartial {
        context: PartialValue {
            kind: PartialKind::Builder,
            target: "Service".to_owned(),
            marked: vec!["greeter".to_owned()],
            optional: Vec::new(),
        },
    };
    for (provider, trait_name) in [
        (BY_NAME, "Greeter"),
        (UseDyn(None), "Greeter"),
        (BY_NAME, "Waver"),
    ] {
        let parent = bound(provider, trait_name, Builder("Service"));
        assert_eq!(
            program().dyn_bound_hint(ON_VALUE, Some(parent)),
            Some(hint.clone()),
            "`{provider:?}` for `{trait_name}`"
        );
    }
}

// Property: no hint is given without an obligation above the bound, under another provider, for a
//   tag that spells no name, and for a provider trait without a consumer trait.
#[test]
fn a_field_without_a_component_or_a_name_gets_no_hint() {
    let hint = |parent| program().dyn_bound_hint(ON_VALUE, parent);
    assert_eq!(hint(None), None);
    for (provider, trait_name) in [
        (Named("GreetHello"), "Greeter"),
        (UseDyn(None), "Greeter"),
        (BY_NAME, "Waver"),
    ] {
        let parent = bound(provider, trait_name, Named("App"));
        assert_eq!(
            hint(Some(parent)),
            None,
            "`{provider:?}` for `{trait_name}`"
        );
    }
}

// Concern: the impl of a `UseDyn` component has other bounds on the field, such as the `Deref` of
//   its value, which the dyn trait would not satisfy.
// Handled: only a bound on a generated dyn trait gets a hint, on a partial value too.
#[test]
fn another_bound_of_the_impl_gets_no_hint() {
    let deref = bound(Named("Ada"), "Deref", Named("App"));
    for context in [Named("App"), Builder("Service")] {
        let parent = bound(BY_NAME, "Greeter", context);
        assert_eq!(
            program().dyn_bound_hint(deref, Some(parent)),
            None,
            "{context:?}"
        );
    }
}

// Property: the cause restates the bound with the type that it is on, and has the hint of a
//   `UseDyn` field exactly where the bound has one.
#[test]
fn a_bound_is_restated_with_its_hint() {
    let cx = program();
    let parent = Some(bound(BY_NAME, "Greeter", Named("App")));
    let hint = cx.dyn_bound_hint(ON_VALUE, parent);
    assert!(hint.is_some());
    let summary = "Ada: DynGreeter<App>".to_owned();
    assert_eq!(
        cx.ordinary_bound(ON_VALUE, parent),
        Bound { summary, fix: hint }
    );
    let plain = TestBound {
        ty: Named("f64"),
        trait_name: "Eq",
        arg: None,
    };
    assert_eq!(
        cx.ordinary_bound(plain, parent),
        Bound {
            summary: "f64: Eq".to_owned(),
            fix: None
        }
    );
}
