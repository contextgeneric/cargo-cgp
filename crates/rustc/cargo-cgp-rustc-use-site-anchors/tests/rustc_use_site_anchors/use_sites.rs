//! The requirements that the items at an error's places give.

use cargo_cgp_leaf::{ResolvedClass, WrapperFailure};
use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_use_site_anchors::{UseSite, UseSiteBlanketTrait, UseSiteConsumer};

use crate::rustc_use_site_anchors::support::{starts, with_program};

/// `App` lacks the field that `Greets` and `Shows` read, and has what `Waves` needs.
const WIRED: &str = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_component(Waver)]
    pub trait CanWave { fn wave(&self); }
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self, value: &T); }
    #[cgp_component(Loader)]
    pub trait CanLoad<T> { fn load(&self) -> T; }
    #[cgp_fn]
    pub fn print_name(&self, #[implicit] name: &str) { let _ = name; }
    pub struct Greets;
    #[cgp_impl(Greets)]
    impl Greeter { fn greet(&self, #[implicit] name: &str) { let _ = name; } }
    #[cgp_impl(new Waves)]
    impl Waver { fn wave(&self) {} }
    #[cgp_impl(new Shows)]
    impl<T> Shower<T> { fn show(&self, _value: &T, #[implicit] name: &str) { let _ = name; } }
    #[cgp_impl(new Loads)]
    impl<T: Default> Loader<T> { fn load(&self, #[implicit] name: &str) -> T { let _ = name; T::default() } }
    #[derive(HasField)]
    pub struct App {}
    delegate_components! {
        App {
            open ShowerComponent;
            GreeterComponent: Greets,
            WaverComponent: Waves,
            LoaderComponent: Loads,
            @ShowerComponent.u8: Shows,
            @ShowerComponent.<T> Vec<T>: Shows,
        }
    }
    pub fn needs_name(_value: &impl PrintName) {}
    pub fn run() { let app = App {}; needs_name(&app) }
";

// Property: a place on the context's definition stands for each component that the context wires
//   and that fails, with the type that an entry of its own names. A component whose entry leaves a
//   type open is left out, and so is one that holds.
#[test]
fn a_context_stands_for_each_wired_component_that_fails() {
    with_program(WIRED, |program| {
        let call = program.place("needs_name(&app)");
        let found = program.read::<UseSite>(call, &[program.place("pub struct App")]);
        let mut found = starts(&found);
        found.sort();
        assert_eq!(found, ["App: CanGreet", "App: CanShow<u8>"]);
    });
}

// Property: no other definition is taken for a context.
#[test]
fn a_provider_or_a_component_is_no_context() {
    with_program(WIRED, |program| {
        let call = program.place("needs_name(&app)");
        for text in [
            "pub struct Greets",
            "#[cgp_component(Greeter)]",
            "pub trait CanWave",
        ] {
            let found = program.read::<UseSite>(call, &[program.place(text)]);
            assert_eq!(found, None, "`{text}`");
        }
    });
}

// Property: a place on a consumer trait without parameters stands for that trait on the context,
//   and one on any other trait does not. A trait that holds gives nothing.
#[test]
fn a_named_consumer_trait_stands_for_itself() {
    with_program(WIRED, |program| {
        let app = program.place("pub struct App");
        for (text, expected) in [
            ("pub trait CanGreet", &["App: CanGreet"][..]),
            ("pub trait CanWave", &[]),
            ("pub trait CanShow", &[]),
        ] {
            let found = program.read::<UseSiteConsumer>(app, &[program.place(text)]);
            assert_eq!(starts(&found), expected, "`{text}`");
        }
        let blanket = program
            .cx
            .tcx
            .def_span(trait_named(program.cx.tcx, "PrintName"));
        assert_eq!(program.read::<UseSiteConsumer>(app, &[blanket]), None);
    });
}

// Property: a place on the trait of a `#[cgp_fn]` stands for that trait on the value at the caret,
//   where no place is on the context's definition. It is no consumer trait, and is not named as
//   one.
#[test]
fn a_named_blanket_trait_is_required_of_the_value_at_the_caret() {
    with_program(WIRED, |program| {
        let blanket = program
            .cx
            .tcx
            .def_span(trait_named(program.cx.tcx, "PrintName"));
        let found = program.read::<UseSiteBlanketTrait>(program.place("&app"), &[blanket]);
        assert_eq!(starts(&found), ["App: PrintName"]);
        let resolved = found.expect("a failure");
        assert_eq!(resolved.class, ResolvedClass::Wrapper(WrapperFailure));
        let consumer = program.place("pub trait CanGreet");
        let found = program.read::<UseSiteBlanketTrait>(program.place("&app"), &[consumer]);
        assert_eq!(found, None, "a consumer trait is the other anchor's");
    });
}
