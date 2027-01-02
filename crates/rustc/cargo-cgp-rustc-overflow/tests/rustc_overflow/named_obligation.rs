//! The obligation that the text of an overflow names.

use cargo_cgp_rustc_overflow::named_obligation;
use cargo_cgp_rustc_testing::with_resolved_tcx;

const PROGRAM: &str = "
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self, value: &T); }
    #[cgp_type]
    pub trait HasItemType { type Item; }
    #[cgp_fn]
    pub fn print_name(&self, #[implicit] name: &str) { let _ = name; }
    pub trait Ordinary {}
    pub struct Provider;
    pub struct KeyA;
    pub struct KeyB;

    pub struct App;
    delegate_components! { App { [KeyA, KeyB]: Provider } }
    delegate_components! { App { GreeterComponent: Provider } }
    pub type Alias = App;

    pub mod first {
        use cgp::prelude::*;
        #[cgp_component(Bower)]
        pub trait CanBow { fn bow(&self); }
        pub struct Twin;
        delegate_components! { Twin { super::KeyA: super::Provider } }
    }
    pub mod second {
        use cgp::prelude::*;
        #[cgp_component(Bower)]
        pub trait CanBow { fn bow(&self); }
        pub struct Twin;
        delegate_components! { Twin { super::KeyA: super::Provider } }
    }
    pub fn inside() {
        pub struct Twin;
        delegate_components! { Twin { KeyA: Provider } }
    }

    pub struct Shop<T>(pub T);
    delegate_components! { Shop<u8> { KeyA: Provider } }
    pub struct View<'a>(pub &'a str);
    delegate_components! { <'a> View<'a> { KeyA: Provider } }
    pub struct Open<T>(pub T);
    delegate_components! { <T> Open<T> { KeyA: Provider } }
    pub struct Plain;
";

/// Check that `requirement` names the obligation that prints as `expected`.
fn check(requirement: &str, expected: Option<&str>) {
    with_resolved_tcx(PROGRAM, |tcx| {
        let named = named_obligation(tcx, requirement).map(|obligation| obligation.to_string());
        assert_eq!(named.as_deref(), expected, "`{requirement}`");
    });
}

// Property: the obligation prints as the bound in the text does, for a context with several
//   entries, for each of several contexts or traits of one name, for a context with a lifetime or
//   with a table on an instance, and for a blanket trait (the postcondition of
//   `named_obligation`).
#[test]
fn a_bound_gives_the_obligation_that_prints_so() {
    for bound in [
        "App: CanGreet",
        "App: PrintName",
        "App: HasItemType",
        "App: first::CanBow",
        "App: second::CanBow",
        "first::Twin: CanGreet",
        "second::Twin: CanGreet",
        "inside::Twin: CanGreet",
        "Shop<u8>: CanGreet",
        "View<'_>: CanGreet",
    ] {
        check(bound, Some(bound));
    }
}

// Property: the requirement on an associated type gives the bound on its trait, whatever the type
//   has to be, and for a trait of the program as for one of `cgp`.
#[test]
fn an_associated_type_gives_the_bound_on_its_trait() {
    for (requirement, bound) in [
        ("<App as HasItemType>::Item == _", "App: HasItemType"),
        ("<App as HasItemType>::Item == String", "App: HasItemType"),
        (
            "<App as cgp::prelude::HasErrorType>::Error == _",
            "App: cgp::prelude::HasErrorType",
        ),
    ] {
        check(requirement, Some(bound));
    }
}

// Property: nothing is named by a type without a table, by the table of a whole generic type, by a
//   name that the compiler does not print, by a trait with parameters, or by a trait that is no
//   consumer or blanket trait.
#[test]
fn any_other_text_names_nothing() {
    for requirement in [
        "Plain: CanGreet",
        "Open<u8>: CanGreet",
        "Shop<u16>: CanGreet",
        "Alias: CanGreet",
        "Twin: CanGreet",
        "App: CanBow",
        "&App: CanGreet",
        "App: CanShow<u8>",
        "App: Ordinary",
        "App: Greeter<App>",
        "App",
    ] {
        check(requirement, None);
    }
}
