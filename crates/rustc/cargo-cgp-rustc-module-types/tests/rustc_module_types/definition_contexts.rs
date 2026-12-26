//! The question of which context a definition is on, answered by the compiler's context.

use cargo_cgp_module_types::{CanReadDefinitionContext as _, DefinitionContexts};
use cargo_cgp_rustc_testing::{place_of, with_tcx};

use crate::rustc_module_types::support::ReaderCx;

/// Check the contexts at the only `place::H` of `items`, a constant that stands in a body: the
/// definition's own and the others, or none outside a definition.
fn check(items: &str, contexts: Option<(Option<&str>, &[&str])>) {
    let source = format!(
        "use cgp::prelude::*;
        #[cgp_component(Greeter)]
        pub trait CanGreet {{ fn greet(&self) -> u8; }}
        pub struct App;
        {items}
        mod place {{ pub const H: u8 = 1; }}
        "
    );
    with_tcx(&source, |tcx| {
        let caret = place_of(tcx, &source, "place::H");
        let found = ReaderCx { tcx }.definition_contexts_at(caret);
        let expected = contexts.map(|(own, others)| DefinitionContexts {
            own: own.map(str::to_owned),
            others: others.iter().map(|&other| other.to_owned()).collect(),
        });
        assert_eq!(found, expected, "{items}");
    });
}

// Property: a place in the body of a CGP definition has the type parameter of its context, the one
//   that the macro writes or the one that the header names, and the other type parameters of the
//   impl. A closure in the body has the same.
#[test]
fn a_definition_has_its_type_parameters() {
    let own = Some("__Context__");
    for (items, own, others) in [
        (
            "#[cgp_fn] pub fn run(&self) -> u8 { place::H }",
            own,
            &[][..],
        ),
        (
            "#[cgp_fn] pub fn run(&self) -> u8 { let make = || place::H; make() }",
            own,
            &[],
        ),
        (
            "#[cgp_fn] pub fn run<'a, Item, const N: usize>(&self, item: &'a [Item; N]) -> u8 { place::H }",
            own,
            &["Item"],
        ),
        (
            "#[cgp_impl(new GreetInner<Inner>)]
             impl<Inner> Greeter { fn greet(&self) -> u8 { place::H } }",
            own,
            &["Inner"],
        ),
        (
            "#[cgp_impl(new GreetHello)] impl<Shop> Greeter for Shop { fn greet(&self) -> u8 { place::H } }",
            Some("Shop"),
            &[],
        ),
        (
            "#[cgp_module] pub mod greetings { use super::place; pub fn run(&self) -> u8 { place::H } }",
            own,
            &[],
        ),
    ] {
        check(items, Some((own, others)));
    }
}

// Property: a provider for a concrete context has no context among its type parameters.
// Concern: the provider can have type parameters, as arguments of the component.
// Handled: only the first argument of the provider trait is the context.
#[test]
fn a_provider_for_a_concrete_context_has_none_of_its_own() {
    for (items, others) in [
        (
            "#[cgp_impl(new GreetHello)] impl Greeter for App { fn greet(&self) -> u8 { place::H } }",
            &[][..],
        ),
        (
            "#[cgp_component(Judge)] pub trait CanJudge<T> { fn judge(&self, value: &T) -> u8; }
             #[cgp_impl(new JudgeAll)] impl<T> Judge<T> for App { fn judge(&self, value: &T) -> u8 { place::H } }",
            &["T"],
        ),
    ] {
        check(items, Some((None, others)));
    }
}

// Property: a place in a body that no macro of CGP wrote is in no definition.
#[test]
fn any_other_body_is_in_no_definition() {
    for items in [
        "pub fn run() -> u8 { place::H }",
        "impl<Shop> CanGreet for Vec<Shop> { fn greet(&self) -> u8 { place::H } }",
        "pub trait Runs { fn run(&self) -> u8; } impl<Shop> Runs for Shop { fn run(&self) -> u8 { place::H } }",
    ] {
        check(items, None);
    }
}
