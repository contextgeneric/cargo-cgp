//! The requirements that the items at an error's places give.

use cargo_cgp_leaf::{ResolvedClass, WrapperFailure};
use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_use_site_anchors::{UseSite, UseSiteBlanketTrait, UseSiteConsumer};
use rustc_errors::codes::E0599;
use rustc_span::{BytePos, Span};

use crate::rustc_use_site_anchors::support::{starts, with_program};

/// `App` lacks the field that `Greets`, `Shows`, and `Guides` read, and has what `Waves` needs.
const WIRED: &str = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_component(Waver)]
    pub trait CanWave { fn wave(&self); }
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self, value: &T); }
    #[cgp_component(Loader)]
    pub trait CanLoad<T> { fn load(&self) -> T; }
    #[cgp_component(Guider)]
    pub trait CanGuide { fn guide<Other: CanGreet>(&self, guest: &Other); }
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
    #[cgp_impl(new Guides)]
    impl Guider {
        fn guide<Other: CanGreet>(&self, _guest: &Other, #[implicit] name: &str) { let _ = name; }
    }
    #[derive(HasField)]
    pub struct App {}
    delegate_components! {
        App {
            open ShowerComponent;
            GuiderComponent: Guides,
            GreeterComponent: Greets,
            WaverComponent: Waves,
            LoaderComponent: Loads,
            @ShowerComponent.u8: Shows,
            @ShowerComponent.u16: Shows,
            @ShowerComponent.<T> Vec<T>: Shows,
        }
    }
    pub fn needs_name(_value: &impl PrintName) {}
    pub fn run() { let app = App {}; needs_name(&app) }
    pub struct Holder { pub app: App }
    pub fn calls(holder: &Holder) {
        holder.app.greet();
        holder.app.wave();
        holder.app.show(&1_u8);
        holder.app.clone();
        holder.app.print_name();
        holder.app.print_twice();
        holder.app.guide(&holder.app);
    }
    #[cgp_fn]
    #[uses(PrintName)]
    pub fn print_twice(&self) { self.print_name(); }
";

// Property: a place on the context's definition stands for each component that the context wires,
//   that fails, and that the failing code names. That is the one whose method is called at the
//   caret, whatever the notes point at. Without a call of such a method, it is each one with a
//   place on one of its two traits. A component whose entry leaves a type open is left out. Of
//   several lookups that grow, the first is kept.
// Concern: rustc points at the definition of the context for every trait that it lacks, such as
//   `Clone`. A component that fails and that nothing uses was then taken for the cause.
// Handled: a component that nothing at the failure names is not asked about.
#[test]
fn a_context_stands_for_each_failing_component_that_the_code_names() {
    with_program(WIRED, |program| {
        let tcx = program.cx.tcx;
        let bound = program.place("needs_name(&app)");
        let greeter = "App: CanGreet";
        let shower = ["App: CanShow<u16>", "App: CanShow<u8>"];
        for (caret, traits, expected) in [
            // A method call.
            (program.place("greet();"), &[][..], &[greeter][..]),
            (program.place("show(&1_u8)"), &[], &shower),
            (program.place("wave();"), &[], &[]),
            (program.place("clone();"), &[], &[]),
            // A bound, with the traits that the notes point at.
            (bound, &[], &[]),
            (bound, &["CanGreet"], &[greeter]),
            (bound, &["Greeter"], &[greeter]),
            (bound, &["CanWave", "CanLoad"], &[]),
            (
                bound,
                &["Shower", "CanGreet"],
                &[greeter, shower[0], shower[1]],
            ),
            // A call whose notes name another component.
            (program.place("greet();"), &["CanShow"], &[greeter]),
        ] {
            let mut places = vec![program.place("pub struct App")];
            places.extend(
                traits
                    .iter()
                    .map(|name| tcx.def_span(trait_named(tcx, name))),
            );
            let found = program.read::<UseSite>(caret, &places);
            let mut requirements = starts(&found);
            let growing = found.and_then(|resolved| resolved.growing);
            assert_eq!(growing.as_ref(), requirements.first());
            requirements.sort();
            assert_eq!(requirements, expected, "{traits:?} at {caret:?}");
        }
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
            let greeter = program.place("pub trait CanGreet");
            let found = program.read::<UseSite>(call, &[greeter, program.place(text)]);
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

// Property: where a place is on a bound that the called method itself has, the trait of that bound
//   stands for the failure, and the trait of the method does not, also with a place on it.
// Concern: the argument that fails such a bound was taken for the receiver of the call.
// Reaches: the caret is the argument, as in rustc's message. `App` is the receiver and the
//   argument, and fails both traits, so either one could be named.
#[test]
fn a_bound_of_the_called_method_is_about_its_argument() {
    with_program(WIRED, |program| {
        let tcx = program.cx.tcx;
        let call = program.place("guide(&holder.app)");
        let argument = argument_of(call, "holder.app");
        let bound = program.place("CanGreet>(&self, guest");
        let bound = bound.with_hi(bound.lo() + BytePos(8));
        let [greet, guide] =
            ["CanGreet", "CanGuide"].map(|name| tcx.def_span(trait_named(tcx, name)));
        let app = program.place("pub struct App");
        for (places, expected) in [
            (&[app, greet, guide, bound][..], "App: CanGreet"),
            (&[app, greet, guide], "App: CanGuide"),
        ] {
            let by_component = program.read::<UseSite>(argument, places);
            assert_eq!(starts(&by_component), [expected], "{places:?}");
            let by_consumer = program.read::<UseSiteConsumer>(argument, places);
            assert_eq!(starts(&by_consumer), [expected], "{places:?}");
        }
    });
}

// Property: for a method call, the trait of a `#[cgp_fn]` stands for itself on the context whose
//   definition a place is on, exactly when a place is on the trait too and the method is its own.
// Concern: a note can point at a trait that the called one needs, which the call does not mean.
#[test]
fn a_called_blanket_trait_is_required_of_the_noted_context() {
    with_program(WIRED, |program| {
        let tcx = program.cx.tcx;
        let app = program.place("pub struct App");
        let [name, twice] =
            ["PrintName", "PrintTwice"].map(|name| tcx.def_span(trait_named(tcx, name)));
        let call_name = program.place("print_name();\n        holder");
        let call_twice = program.place("print_twice();");
        for (caret, places, expected) in [
            (call_name, &[app, name][..], &["App: PrintName"][..]),
            (call_twice, &[app, twice], &["App: PrintTwice"]),
            (call_twice, &[app, twice, name], &["App: PrintTwice"]),
            (call_twice, &[app, name], &[]),
            (call_twice, &[app], &[]),
            (call_twice, &[twice], &[]),
        ] {
            let found = program.read_code::<UseSiteBlanketTrait>(Some(E0599), caret, places);
            assert_eq!(starts(&found), expected, "{places:?} at {caret:?}");
        }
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

/// `App`, `Item`, and `Holder` lack both traits. `Item` has an entry for the component of `App`.
const BESIDE: &str = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_impl(new Greets)]
    impl Greeter { fn greet(&self, #[implicit] name: &str) { let _ = name; } }
    #[cgp_fn]
    pub fn print_name(&self, #[implicit] name: &str) { let _ = name; }
    #[derive(HasField)]
    pub struct App {}
    #[derive(HasField)]
    pub struct Item {}
    pub struct Holder { pub app: App }
    delegate_components! { App { GreeterComponent: Greets } }
    delegate_components! { Item { GreeterComponent: Greets } }
    pub fn needs_both<T: CanGreet + PrintName>(_value: &T) {}
    pub fn run(holder: Holder) { needs_both(&holder.app) }
    pub fn pass(holder: Holder) { needs_both(holder_app(&holder)) }
    pub fn holder_app(holder: &Holder) -> &App { &holder.app }
";

// Property: a type is the context exactly when a text says that it needs the trait: in a note, in
//   the headline, in a label, or by the bound on the provider trait that the context itself has to
//   meet. No type is one where the texts ask for the trait on another type, or for another trait.
// Concern: rustc marks the definition of a type that fails another bound further down, such as
//   `Display` of an `Item` that `App` prints. That type lacks the trait as well, like almost every
//   type, and was blamed for its wiring.
// Handled: the texts decide, and not the places.
// Reaches: every case marks the definitions of `App` and of `Item`, and the trait.
#[test]
fn the_texts_decide_which_marked_type_is_the_context() {
    with_program(BESIDE, |program| {
        let tcx = program.cx.tcx;
        let trait_at = |name| tcx.def_span(trait_named(tcx, name));
        let marked = ["pub struct App", "pub struct Item"].map(|text| program.place(text));
        let places = |name| [&marked[..], &[trait_at(name)]].concat();
        let caret = program.place("&holder.app)");
        for (texts, context) in [
            (
                &["required for `App` to implement `CanGreet`"][..],
                Some("App"),
            ),
            (
                &["the trait bound `App: CanGreet` is not satisfied"],
                Some("App"),
            ),
            (
                &["method not found for this struct because it doesn't satisfy `App: CanGreet`"],
                Some("App"),
            ),
            (
                &["the trait `CanGreet` is not implemented for `App`"],
                Some("App"),
            ),
            (
                &["required for `App` to implement `for<'a> CanGreet`"],
                Some("App"),
            ),
            (
                &["required for `App` to implement `Greeter<App>`"],
                Some("App"),
            ),
            (
                &["required for `Item` to implement `CanGreet`"],
                Some("Item"),
            ),
            (&["required for `App` to implement `Greeter<Item>`"], None),
            (&["`Item` doesn't implement `std::fmt::Display`"], None),
            (
                &["required for `Greets` to implement `IsProviderFor<GreeterComponent, App>`"],
                None,
            ),
            (&["required for `other::App` to implement `CanGreet`"], None),
            (&[], None),
        ] {
            let expected = context.map(|context| format!("{context}: CanGreet"));
            let expected = Vec::from_iter(expected);
            let places = places("CanGreet");
            let found = program.read_texts::<UseSite>(None, caret, &places, texts);
            assert_eq!(starts(&found), expected, "by component: {texts:?}");
            let found = program.read_texts::<UseSiteConsumer>(None, caret, &places, texts);
            assert_eq!(starts(&found), expected, "by consumer: {texts:?}");
        }
        for (context, other) in [("App", "Item"), ("Item", "App")] {
            let text = format!("required for `{context}` to implement `PrintName`");
            let beside = format!("required for `{other}` to implement `CanGreet`");
            let places = places("PrintName");
            let texts = [text.as_str(), beside.as_str()];
            let found = program.read_texts::<UseSiteBlanketTrait>(None, caret, &places, &texts);
            assert_eq!(starts(&found), [format!("{context}: PrintName")]);
        }
    });
}

// Property: of the values at the caret, the one whose type the texts ask for the trait is the
//   context. Where no value has that type, there is none.
// Concern: the smallest expression at the caret can be a struct that only leads to the context, as
//   `holder` does in `holder_app(&holder)`, and it lacks the trait as well.
#[test]
fn a_value_beside_the_context_is_passed_over() {
    with_program(BESIDE, |program| {
        let tcx = program.cx.tcx;
        let greet = [tcx.def_span(trait_named(tcx, "CanGreet"))];
        let texts = ["required for `App` to implement `CanGreet`"];
        for (argument, expected) in [
            ("holder_app(&holder))", &["App: CanGreet"][..]),
            ("&holder.app)", &[]),
        ] {
            let caret = program.place(argument);
            let caret = caret.with_hi(caret.hi() - BytePos(1));
            let found = program.read_texts::<UseSiteConsumer>(None, caret, &greet, &texts);
            assert_eq!(starts(&found), expected, "`{argument}`");
        }
    });
}
