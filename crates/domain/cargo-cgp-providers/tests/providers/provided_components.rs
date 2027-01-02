//! The other components that a wired type provides, over a program given as lists.

use cargo_cgp_providers::CanFindProvidedComponents as _;

use crate::providers::fact_cx::TestTy::{self, Named, Param};
use crate::providers::fact_cx::{APP, TestBound, TestComponent, TestFactCx};

const OTHER: TestTy = Named("Other");
const SAY_ALL: TestTy = Named("SayAll");

/// The impl or the obligation that `SayAll` implements `trait_name` for `args`.
fn say_all(trait_name: &'static str, args: &'static [TestTy]) -> TestBound {
    TestBound {
        ty: SAY_ALL,
        trait_name,
        args,
    }
}

/// A program with a component of one context for each of `traits`, and with `impls`.
fn program(traits: &[&'static str], impls: &[TestBound]) -> TestFactCx {
    TestFactCx {
        components: traits
            .iter()
            .map(|&provider_trait| TestComponent {
                provider_trait,
                consumer_trait: None,
                params: &["Context"],
            })
            .collect(),
        impls: impls.iter().map(|&bound| ("impl", bound)).collect(),
        ..TestFactCx::default()
    }
}

/// The provider traits of the components that `cx` finds beside that of `parent`.
fn named(cx: &TestFactCx, parent: TestBound) -> Vec<String> {
    let found = cx.provided_components(parent);
    for provided in &found {
        let key = format!("{}Component", provided.provider_trait);
        assert_eq!(provided.component, key, "the key is the component's own");
    }
    found
        .into_iter()
        .map(|provided| provided.provider_trait)
        .collect()
}

// Property: a component is named exactly when the type provides it for the context of the
//   obligation.
#[test]
fn a_component_is_confirmed_for_the_context() {
    let cx = program(
        &["Greeter", "Farewell", "Waver"],
        &[say_all("Farewell", &[APP]), say_all("Waver", &[OTHER])],
    );
    assert_eq!(named(&cx, say_all("Greeter", &[APP])), ["Farewell"]);
    assert_eq!(named(&cx, say_all("Greeter", &[OTHER])), ["Waver"]);
}

// Property: the component of the obligation is not named, and of the others the first three are.
#[test]
fn the_first_three_others_are_named() {
    let traits = ["Farewell", "Greeter", "Waver", "Bower", "Nodder"];
    let impls = traits.map(|name| say_all(name, &[Param]));
    let cx = program(&traits, &impls);
    let farewell = named(&cx, say_all("Farewell", &[APP]));
    assert_eq!(farewell, ["Greeter", "Waver", "Bower"]);
    let greeter = named(&cx, say_all("Greeter", &[APP]));
    assert_eq!(greeter, ["Farewell", "Waver", "Bower"]);
}

// Property: a trait that the type implements is no component when it is ordinary, and takes no
//   place among the three. A component with a parameter is not named either.
#[test]
fn an_ordinary_trait_or_a_parameter_names_nothing() {
    let mut cx = program(
        &["Greeter", "Waver"],
        &[
            say_all("Plain", &[APP]),
            say_all("Shower", &[APP, Param]),
            say_all("Waver", &[APP]),
        ],
    );
    cx.ordinary_traits = vec!["Plain", "Plain", "Plain"];
    cx.components.push(TestComponent {
        provider_trait: "Shower",
        consumer_trait: None,
        params: &["Context", "Value"],
    });
    assert_eq!(named(&cx, say_all("Greeter", &[APP])), ["Waver"]);
}

// Property: nothing is named without a context that is known.
#[test]
fn no_component_is_named_without_a_known_context() {
    let cx = program(&["Greeter", "Waver"], &[say_all("Waver", &[Param])]);
    assert_eq!(named(&cx, say_all("Greeter", &[APP])), ["Waver"]);
    assert_eq!(named(&cx, say_all("Greeter", &[Param])), [""; 0]);
    assert_eq!(named(&cx, say_all("CanGreet", &[])), [""; 0]);
}
