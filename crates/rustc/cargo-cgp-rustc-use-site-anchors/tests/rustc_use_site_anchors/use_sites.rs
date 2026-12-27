//! The requirements that the items at an error's places give.

use cargo_cgp_leaf::{ResolvedClass, WrapperFailure};
use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_use_site_anchors::{UseSite, UseSiteBlanketTrait, UseSiteConsumer};
use rustc_span::{BytePos, Span};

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
//   type open is left out, and so is one that holds. Of several lookups that grow, the first is
//   kept.
#[test]
fn a_context_stands_for_each_wired_component_that_fails() {
    with_program(WIRED, |program| {
        let call = program.place("needs_name(&app)");
        let found = program.read::<UseSite>(call, &[program.place("pub struct App")]);
        let mut requirements = starts(&found);
        let growing = found.and_then(|resolved| resolved.growing);
        assert_eq!(growing.as_ref(), requirements.first());
        requirements.sort();
        assert_eq!(requirements, ["App: CanGreet", "App: CanShow<u8>"]);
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

/// `App` lacks the field that `Greets` reads, and the body of `Greets` makes a `Mark`, for which
/// nothing is wired. `$NAME` is the name of the variables that hold an `App`.
const CALLS: &str = "
    pub struct Mark;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self) -> Mark; }
    #[cgp_impl(new Greets)]
    impl Greeter { fn greet(&self, #[implicit] name: &str) -> Mark { let _ = name; Mark } }
    #[cgp_fn]
    pub fn mark_name(&self, #[implicit] name: &str) -> Mark { let _ = name; Mark }
    #[derive(HasField)]
    pub struct App {}
    delegate_components! { App { GreeterComponent: Greets } }
    pub fn needs_greeter(_value: &impl CanGreet) {}
    pub fn needs_mark(_value: &impl MarkName) {}
    pub fn by_path($NAME: App) { let _ = CanGreet::greet(&$NAME); }
    pub fn by_bound($NAME: App) { needs_greeter(&$NAME) }
    pub fn by_blanket_bound($NAME: App) { needs_mark(&$NAME) }
";

// Property: for all names of the argument, a call by path and a bound of a generic function stand
//   for the trait on the argument's type.
// Concern: rustc's notes also point at the provider's impl, whose body holds values of other types.
//   A name longer than such a value was passed over for it, since the shortest expression comes
//   first.
// Handled: the value is looked for at the caret alone.
// Reaches: the places hold the provider's impl and the trait, as those of rustc's message do, and
//   `Mark` lacks both traits.
#[test]
fn the_length_of_the_argument_does_not_change_the_context() {
    for name in ["app", "user", "application"] {
        with_program(&CALLS.replace("$NAME", name), |program| {
            let greeter = program.place("pub trait CanGreet");
            let provider = program
                .place("fn greet(&self, #[implicit] name: &str) -> Mark { let _ = name; Mark }");
            for call in [
                format!("CanGreet::greet(&{name})"),
                format!("needs_greeter(&{name})"),
            ] {
                let argument = argument_of(program.place(&call), name);
                let found = program.read::<UseSiteConsumer>(argument, &[provider, greeter]);
                assert_eq!(starts(&found), ["App: CanGreet"], "`{call}`");
            }
            let blanket = program
                .cx
                .tcx
                .def_span(trait_named(program.cx.tcx, "MarkName"));
            let body = program.place(
                "pub fn mark_name(&self, #[implicit] name: &str) -> Mark { let _ = name; Mark }",
            );
            let argument = argument_of(program.place(&format!("needs_mark(&{name})")), name);
            let found = program.read::<UseSiteBlanketTrait>(argument, &[body, blanket]);
            assert_eq!(starts(&found), ["App: MarkName"], "`needs_mark(&{name})`");
        });
    }
}

/// The place of the argument `&name`, which ends the call at `call` before its parenthesis.
fn argument_of(call: Span, name: &str) -> Span {
    let end = call.hi() - BytePos(1);
    let len = u32::try_from(name.len() + 1).expect("a short name");
    call.with_hi(end).with_lo(end - BytePos(len))
}
