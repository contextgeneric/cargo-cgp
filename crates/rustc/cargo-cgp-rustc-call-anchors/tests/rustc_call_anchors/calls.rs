//! The requirement that each kind of failing call stands for.

use cargo_cgp_leaf::{ConsumerFailure, DataOperationFailure, Leaf, ResolvedClass, WrapperFailure};
use cargo_cgp_rustc_call_anchors::{BoundCall, CallSite, DataCall, DispatchCall, ProviderCall};
use rustc_span::Span;

use crate::rustc_call_anchors::support::{starts, with_program};

/// `App` lacks all that the calls need, but for `CanWave`.
const CALLS: &str = "
    use cgp::core::field::traits::{BuildField, HasBuilder};
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self, value: &T); }
    pub trait CanWave { fn wave(&self) {} }
    #[cgp_fn]
    pub fn print_name(&self, #[implicit] name: &str) { let _ = name; }
    #[cgp_auto_dispatch]
    pub trait HasArea { fn area(&self) -> u8; }
    #[derive(HasField)]
    pub struct App {}
    impl CanWave for App {}
    pub struct Greets;
    pub struct Circle;
    pub enum Shape { Circle(Circle) }
    #[derive(CgpData)]
    pub struct Person { pub age: u8 }
    pub fn needs<C: CanGreet + Clone>(_context: &C) {}
    pub fn needs_two<C: CanGreet, D: CanShow<C>>(_context: &D) {}
    pub struct Needs<C: CanGreet + Clone>(pub C);
    pub struct NeedsWhere<C>(pub C) where C: CanGreet;
    pub struct NeedsTwo<'a, C: CanGreet, D: CanShow<C>>(pub &'a D, pub PhantomData<C>);
    pub struct NeedsPlain<C: Clone>(pub C);
    pub enum Choice<C: CanGreet> { One(C) }
    pub struct Fields<C: CanGreet> { pub one: C }
    pub fn each<C: core::clone::Clone + self::CanGreet, D: self::CanShow<C>>(_context: &D) {}
    pub struct Each<C: std::clone::Clone + crate::CanGreet>(pub C);
    pub fn calls_each(app: App) {
        each::<App, App>(app);
        Each(app);
    }
    pub fn constructs(app: App) {
        Needs(app);
        Needs::<App>(app);
        NeedsWhere(app);
        NeedsTwo::<App, App>(&app, PhantomData);
        NeedsTwo::<Waver, App>(&app, PhantomData);
        NeedsPlain(app);
        Choice::One(app);
        Fields { one: app };
    }
    pub struct Waver;
    impl CanGreet for Waver { fn greet(&self) {} }
    pub fn on_app(app: &App, shape: &Shape) {
        app.greet();
        app.show(&1u8);
        app.print_name();
        app.wave();
        shape.area();
        needs(app);
        needs_two::<App, App>(app);
        Greets::greet(app);
        Greets::show(app, &2u8);
        Person::builder()
            .build_field(PhantomData::<Symbol!(\"age\")>, 1u8)
            .build_field(PhantomData::<Symbol!(\"age\")>, 2u8);
    }
    pub struct Held<T>(pub T);
    pub mod apart {
        #[cgp::prelude::cgp_component(Hider)]
        pub trait CanHide { fn hide(&self); }
    }
    pub fn on_others<T>(app: &App, held: &Held<T>) { needs(held); Greets::hide(app) }
    pub fn hiding<C>(context: &C) { context.hide () }
    pub struct Wired;
    delegate_components! { Wired { HiderComponent: Greets } }
    use self::apart::HiderComponent;
    pub struct Handle(pub Wired);
    impl core::ops::Deref for Handle {
        type Target = Wired;
        fn deref(&self) -> &Wired { &self.0 }
    }
    pub struct OwnHandle(pub App);
    impl core::ops::Deref for OwnHandle {
        type Target = App;
        fn deref(&self) -> &App { &self.0 }
    }
    pub fn on_handles(wired: &Wired, handle: &Handle, own: &OwnHandle) {
        wired.greet();
        handle.greet();
        own.greet();
    }
    pub fn not_imported(app: &App) { app.hide() }
    pub fn imported(app: &App) { use self::apart::CanHide; app . hide() }
    pub fn unnamed(app: &App) { use self::apart::CanHide as _; app. hide() }
    pub fn renamed(app: &App) { use self::apart::CanHide as Hides; app .hide() }
    pub fn unbounded<C>(context: &C) { context.greet () }
    pub fn unbounded_two<C>(context: &C) { context.show (&1u8) }
    pub fn bounded<C: CanGreet>(context: &C) { context.greet  () }
    pub struct Host<C>(pub C);
    impl<C> Host<C> { pub fn host(context: &C) { context.greet   () } }
";

// Property: a method of a consumer trait or of a `#[cgp_fn]` stands for its trait on the receiver,
//   with the types that the arguments fix. One that holds gives nothing.
#[test]
fn a_method_stands_for_its_trait() {
    let consumer = ResolvedClass::Consumer(ConsumerFailure);
    with_program(CALLS, |program| {
        for (text, expected, class) in [
            ("app.greet()", "App: CanGreet", consumer.clone()),
            ("app.show(&1u8)", "App: CanShow<u8>", consumer),
            (
                "app.print_name()",
                "App: PrintName",
                ResolvedClass::Wrapper(WrapperFailure),
            ),
        ] {
            let found = program.read::<CallSite>(program.place(text), &[]);
            assert_eq!(starts(&found), [expected], "`{text}`");
            assert_eq!(found.expect("a failure").class, class, "`{text}`");
        }
        for text in ["app.wave()", "needs(app)"] {
            let found = program.read::<CallSite>(program.place(text), &[]);
            assert_eq!(found, None, "`{text}`");
        }
    });
}

// Property: a method called on a type parameter that lacks the bound stands for the bound, when the
//   one consumer trait of the method takes no parameters. A parameter with the bound gives nothing,
//   and neither does a trait that is not in scope. The anchor for a method that the compiler did
//   not find reads such a call too.
// Concern: the item that declares the parameter can be an impl, which has no name to report.
// Handled: such a parameter gives nothing.
#[test]
fn a_method_of_a_type_parameter_stands_for_the_bound() {
    with_program(CALLS, |program| {
        for (text, expected) in [
            ("context.greet ()", &["C in unbounded: CanGreet"][..]),
            ("context.show (&1u8)", &[]),
            ("context.greet  ()", &[]),
            ("context.greet   ()", &[]),
            ("context.hide ()", &[]),
        ] {
            let found = program.read::<CallSite>(program.place(text), &[]);
            assert_eq!(starts(&found), expected, "`{text}`");
            let found = program.read::<DispatchCall>(program.place(text), &[]);
            assert_eq!(starts(&found), expected, "`{text}`");
        }
    });
}

/// Functions that lack a bound, each in a module that imports the consumer trait in its own way.
const UNBOUNDED: &str = "
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    pub trait HasPort {}
    pub fn declared<C>(value: &C) { value.greet() }
    pub fn with_bound<C: HasPort>(value: &C) { value .greet() }
    pub fn of_impl_trait(value: &impl HasPort) { value. greet() }
    pub mod imported { use super::CanGreet; pub fn run<C>(value: &C) { value.greet () } }
    pub mod renamed { use super::CanGreet as Greets; pub fn run<C>(value: &C) { value .greet () } }
    pub mod unnamed { use super::CanGreet as _; pub fn run<C>(value: &C) { value. greet () } }
    pub mod inside { pub fn run<C>(value: &C) { use super::CanGreet; value . greet () } }
    pub fn around() { use self::imported2::CanWave; fn run<C>(value: &C) { value.wave() } }
    pub mod imported2 {
        #[cgp::prelude::cgp_component(Waver)]
        pub trait CanWave { fn wave(&self); }
    }
";

// Property: the cause of a missing bound has the bound to add exactly when the signature can write
//   it: the parameter has a name, and the trait's own name is in scope where the function stands.
#[test]
fn a_missing_bound_is_given_where_the_signature_can_write_it() {
    with_program(UNBOUNDED, |program| {
        for (text, expected) in [
            ("value.greet()", Some("C: CanGreet")),
            ("value .greet()", Some("C: CanGreet")),
            ("value. greet()", None),
            ("value.greet ()", Some("C: CanGreet")),
            ("value .greet ()", None),
            ("value. greet ()", None),
            ("value . greet ()", None),
            ("value.wave()", Some("C: CanWave")),
        ] {
            let found = program.read::<CallSite>(program.place(text), &[]);
            let found = found.unwrap_or_else(|| panic!("`{text}` lacks a bound"));
            let bounds = found.causes.iter().map(|cause| match &cause.leaf {
                Leaf::UnboundedParameter(cause) => cause.bound.as_deref(),
                leaf => panic!("{leaf:?} is no missing bound"),
            });
            assert_eq!(bounds.collect::<Vec<_>>(), [expected], "`{text}`");
        }
    });
}

// Property: the anchor for a method that the compiler did not find takes a trait of
//   `#[cgp_auto_dispatch]`, and a consumer or blanket trait exactly when the trait is in scope at
//   the call, under any name or under none.
// Concern: a receiver without wiring can lead to a context by `Deref`, and the call then means the
//   context's trait. Blaming the receiver would ask to wire a type that is no context.
// Handled: such a receiver gives nothing. One that leads to a type without wiring stands for
//   itself.
#[test]
fn a_method_that_is_not_found_stands_for_a_trait_in_scope() {
    with_program(CALLS, |program| {
        for (text, expected) in [
            ("shape.area()", &["Shape: HasArea"][..]),
            ("app.greet()", &["App: CanGreet"]),
            ("app.print_name()", &["App: PrintName"]),
            ("app.wave()", &[]),
            ("app.hide()", &[]),
            ("app . hide()", &["App: CanHide"]),
            ("app. hide()", &["App: CanHide"]),
            ("app .hide()", &["App: CanHide"]),
            ("wired.greet()", &["Wired: CanGreet"]),
            ("handle.greet()", &[]),
            ("own.greet()", &["OwnHandle: CanGreet"]),
        ] {
            let found = program.read::<DispatchCall>(program.place(text), &[]);
            assert_eq!(starts(&found), expected, "`{text}`");
        }
    });
}

// Property: an operation on extensible data stands for its trait on the partial value that the
//   calls before it made.
#[test]
fn a_data_operation_stands_for_its_trait_on_the_partial_value() {
    with_program(CALLS, |program| {
        let last = program.place(".build_field(PhantomData::<Symbol!(\"age\")>, 2u8)");
        let found = program.read::<DataCall>(last, &[]);
        let [start] = &starts(&found)[..] else {
            panic!("one start");
        };
        assert!(
            start.starts_with("__PartialPerson<IsPresent>: BuildField<"),
            "{start}"
        );
        let class = found.expect("a failure").class;
        assert_eq!(class, ResolvedClass::DataOperation(DataOperationFailure));
        let found = program.read::<DataCall>(program.place("app.greet()"), &[]);
        assert_eq!(found, None, "a method of a consumer trait");
    });
}

// Property: a function called on a provider stands for the provider trait, with the context that
//   the call passes. A trait that is not in scope at the call is not one of them.
#[test]
fn a_call_on_a_provider_starts_at_the_provider() {
    with_program(CALLS, |program| {
        for (text, expected) in [
            ("Greets::greet(app)", "Greets: Greeter<App>"),
            ("Greets::show(app, &2u8)", "Greets: Shower<App, u8>"),
        ] {
            let found = program.read::<ProviderCall>(program.place(text), &[]);
            assert_eq!(starts(&found), [expected], "`{text}`");
            assert_eq!(found.expect("a failure").context, "App");
        }
        for text in ["app.greet()", "Greets::hide(app)"] {
            let found = program.read::<ProviderCall>(program.place(text), &[]);
            assert_eq!(found, None, "`{text}`");
        }
    });
}

// Property: a call of a generic function stands for the first of its bounds on a trait of CGP that
//   fails for a context, with the types that the call writes or passes. An ordinary bound is not
//   one of them, and neither is a bound on a type with a type parameter.
#[test]
fn a_generic_function_stands_for_its_bounds() {
    with_program(CALLS, |program| {
        for (text, expected) in [
            ("needs(app)", "App: CanGreet"),
            ("needs_two::<App, App>(app)", "App: CanGreet"),
        ] {
            let found = program.read::<BoundCall>(program.callee(text), &[]);
            assert_eq!(starts(&found), [expected], "`{text}`");
        }
        for text in ["app.greet()", "needs(held)"] {
            let found = program.read::<BoundCall>(program.callee(text), &[]);
            assert_eq!(found, None, "`{text}`");
        }
    });
}

// Concern: an error on one bound of a call could be taken for the failure of another one, and
//   disappear as its repeat.
// Handled: rustc's note points at the bound, and that bound alone is read.
// Property: with a bound of the declaration among the places of an error, the call stands for that
//   bound, or for nothing where it is an ordinary one. Any other place changes nothing.
#[test]
fn a_call_stands_for_the_bound_that_the_error_names() {
    with_program(CALLS, |program| {
        for (text, note, expected) in [
            (
                "each::<App, App>(app)",
                "self::CanGreet",
                &["App: CanGreet"][..],
            ),
            (
                "each::<App, App>(app)",
                "self::CanShow<C>",
                &["App: CanShow<App>"],
            ),
            ("each::<App, App>(app)", "core::clone::Clone", &[]),
            (
                "each::<App, App>(app)",
                "impl CanWave for App",
                &["App: CanGreet"],
            ),
            ("Each(app)", "crate::CanGreet", &["App: CanGreet"]),
            ("Each(app)", "std::clone::Clone", &[]),
        ] {
            let found = program.read::<BoundCall>(program.callee(text), &[program.place(note)]);
            assert_eq!(starts(&found), expected, "`{text}` with a note on `{note}`");
        }
    });
}

// Concern: the value that a call gives can lack a trait too, as `Needs(app)` in `keep(Needs(app))`.
//   That error could be taken for the failure of the call's own bound, and disappear as its repeat.
// Handled: rustc marks the whole call there, and the function or an argument for a bound of the
//   call. An error that points at a bound of the declaration is on that bound, whatever it marks.
// Property: an error on a whole call that points at no bound of its declaration gives nothing.
#[test]
fn an_error_on_the_value_of_a_call_is_not_one_on_its_bounds() {
    with_program(CALLS, |program| {
        for (text, own_bound) in [
            ("each::<App, App>(app)", "self::CanGreet"),
            ("Each(app)", "crate::CanGreet"),
        ] {
            let read = |place, notes: &[Span]| starts(&program.read::<BoundCall>(place, notes));
            let of_another = program.place("impl CanWave for App");
            assert_eq!(read(program.place(text), &[]), [""; 0], "`{text}`");
            assert_eq!(
                read(program.place(text), &[of_another]),
                [""; 0],
                "`{text}`"
            );
            let named = program.place(own_bound);
            assert_eq!(read(program.place(text), &[named]), ["App: CanGreet"]);
            assert_eq!(read(program.callee(text), &[of_another]), ["App: CanGreet"]);
        }
    });
}

// Property: the constructor of a tuple struct stands for the bounds of the struct, as a function
//   with the same bounds does, wherever the declaration writes them and whether the call writes the
//   types. That of an enum's variant is no such call, and neither is a struct literal.
#[test]
fn a_constructor_stands_for_the_bounds_of_its_struct() {
    with_program(CALLS, |program| {
        for (text, expected) in [
            ("Needs(app)", &["App: CanGreet"][..]),
            ("Needs::<App>(app)", &["App: CanGreet"]),
            ("NeedsWhere(app)", &["App: CanGreet"]),
            (
                "NeedsTwo::<App, App>(&app, PhantomData)",
                &["App: CanGreet"],
            ),
            (
                "NeedsTwo::<Waver, App>(&app, PhantomData)",
                &["App: CanShow<Waver>"],
            ),
            ("NeedsPlain(app)", &[]),
            ("Choice::One(app)", &[]),
            ("Fields { one: app }", &[]),
        ] {
            let found = program.read::<BoundCall>(program.callee(text), &[]);
            assert_eq!(starts(&found), expected, "`{text}`");
        }
    });
}
