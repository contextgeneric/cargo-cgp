//! The question of which context a definition is on, answered by the compiler's context.

use cargo_cgp_module_types::CanReadDefinitionContext as _;
use cargo_cgp_rustc_testing::{place_of, with_tcx};

use crate::rustc_module_types::support::ReaderCx;

/// Check the context at the only `HERE` of `items`, a constant that stands in a body.
fn check(items: &str, context: Option<&str>) {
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
        let found = ReaderCx { tcx }.definition_context_at(caret);
        assert_eq!(found.as_deref(), context, "{items}");
    });
}

// Property: a place in the body of a CGP definition has the type parameter of its context: the one
//   that the macro writes, or the one that the header names. A closure in the body has the same.
#[test]
fn a_definition_is_on_its_type_parameter() {
    for (items, context) in [
        (
            "#[cgp_fn] pub fn run(&self) -> u8 { place::H }",
            "__Context__",
        ),
        (
            "#[cgp_fn] pub fn run(&self) -> u8 { let make = || place::H; make() }",
            "__Context__",
        ),
        (
            "#[cgp_impl(new GreetInner<Inner>)]
             impl<Inner> Greeter { fn greet(&self) -> u8 { place::H } }",
            "__Context__",
        ),
        (
            "#[cgp_impl(new GreetHello)] impl<Shop> Greeter for Shop { fn greet(&self) -> u8 { place::H } }",
            "Shop",
        ),
        (
            "#[cgp_module] pub mod greetings { use super::place; pub fn run(&self) -> u8 { place::H } }",
            "__Context__",
        ),
    ] {
        check(items, Some(context));
    }
}

// Property: a place in any other body has none, and neither has one in a provider for a concrete
//   context.
// Concern: a provider for a concrete context can have type parameters, as arguments of the
//   component.
// Handled: only the first argument of the provider trait is the context.
#[test]
fn any_other_body_is_on_no_context() {
    for items in [
        "pub fn run() -> u8 { place::H }",
        "impl<Shop> CanGreet for Vec<Shop> { fn greet(&self) -> u8 { place::H } }",
        "pub trait Runs { fn run(&self) -> u8; } impl<Shop> Runs for Shop { fn run(&self) -> u8 { place::H } }",
        "#[cgp_impl(new GreetHello)] impl Greeter for App { fn greet(&self) -> u8 { place::H } }",
        "#[cgp_component(Judge)] pub trait CanJudge<T> { fn judge(&self, value: &T) -> u8; }
         #[cgp_impl(new JudgeAll)] impl<T> Judge<T> for App { fn judge(&self, value: &T) -> u8 { place::H } }",
    ] {
        check(items, None);
    }
}
