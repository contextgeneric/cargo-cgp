//! The questions on the calls of a body and on the traits that they mean, answered by the
//! compiler's context.

use cargo_cgp_facts::{
    BodyCall, CanListBodyCalls as _, CanLocateDefinition as _, CanNameItem as _,
    CanNameTypeParam as _, CanReadImplHeader as _, WrittenType,
};
use cargo_cgp_rustc_testing::{definition_of, last_place_of};
use cargo_cgp_undeclared_traits::{
    CanFindImplParam as _, CanListTraitFunctions as _, CanPrintTraitBound as _,
    CanReadCallScope as _, CanReadFixedArguments as _, CanReadHeaderArguments as _,
    CanReadReceiverType as _, CanRecognizeBlanketTrait as _, CanRecognizeHeldType as _,
    ReceiverType,
};
use rustc_hir::def_id::DefId;

use crate::rustc_undeclared_traits::support::{ReaderCx, trait_named, with_items};

/// The calls whose function's name is the last `name` in `source` that `before` stands before.
fn calls_of<'tcx>(
    cx: ReaderCx<'tcx>,
    source: &str,
    before: &str,
    name: &str,
) -> Vec<BodyCall<ReaderCx<'tcx>>> {
    let whole = last_place_of(cx.tcx, source, &format!("{before}{name}"));
    let start = whole.hi() - rustc_span::BytePos(u32::try_from(name.len()).expect("a short name"));
    cx.body_calls_at(whole.with_lo(start))
}

/// The one call of `name` after `before`.
fn call_of<'tcx>(
    cx: ReaderCx<'tcx>,
    source: &str,
    before: &str,
    name: &str,
) -> BodyCall<ReaderCx<'tcx>> {
    let mut calls = calls_of(cx, source, before, name);
    assert_eq!(calls.len(), 1, "one call of `{name}` after `{before}`");
    calls.remove(0)
}

/// The impl of the trait named `trait_name` in the program for a type whose text is `for_type`.
fn impl_of(cx: ReaderCx<'_>, trait_name: &str, for_type: &str) -> DefId {
    let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, trait_name));
    let found = impls.find(|&impl_did| {
        impl_did.is_local() && cx.tcx.type_of(impl_did).skip_binder().to_string() == for_type
    });
    found.unwrap_or_else(|| panic!("no impl of `{trait_name}` is for `{for_type}`"))
}

/// What `written` names, with the name of a parameter or of the trait of an impl.
fn read_written<'tcx>(cx: ReaderCx<'tcx>, written: WrittenType<ReaderCx<'tcx>>) -> String {
    match written {
        WrittenType::<ReaderCx<'_>>::Param(param) => format!("param {}", cx.item_name(param)),
        WrittenType::<ReaderCx<'_>>::ImplSelf(impl_did) => {
            let header = cx.impl_header(impl_did);
            format!("self of {}", cx.item_name(header.trait_did))
        }
        WrittenType::<ReaderCx<'_>>::Definition => "definition".to_owned(),
        WrittenType::<ReaderCx<'_>>::Other => "other".to_owned(),
    }
}

// Property: a receiver is read by the annotation of its `let`, or by the parameter that it is,
//   through variables that copy it and without references. Any other receiver is unread.
#[test]
fn a_receiver_is_read_by_what_declares_it() {
    let items = "
        pub trait Go { fn go(&self) {} }
        impl<T: ?Sized> Go for T {}
        #[cgp_component(Mover)]
        pub trait CanMove { fn step(&mut self, text: &str); }
        #[cgp_impl(new MoveAll)]
        impl Mover {
            fn step(&mut self, text: &str) {
                /*a*/ self.go();
                /*b*/ text.go();
                let copy = text;
                let again = copy;
                /*c*/ again.go();
                let named: &&Self = &&*self;
                let of_named = named;
                /*d*/ of_named.go();
                let number: u8 = 1;
                /*e*/ number.go();
                let (left, _) = (1_u8, 2_u8);
                /*f*/ left.go();
                let made = String::new();
                /*g*/ made.go();
                /*h*/ text.trim().go();
                let run = |inner: &str| /*i*/ inner.go();
                run(text);
            }
        }
        #[cgp_fn]
        pub fn wave(&self) {
            let named: &Self = self;
            /*j*/ named.go();
        }";
    with_items(items, |cx, source| {
        for (before, expected) in [
            ("/*a*/ self.", "__Context__"),
            ("/*b*/ text.", "str"),
            ("/*c*/ again.", "str"),
            ("/*d*/ of_named.", "annotated param __Context__"),
            ("/*e*/ number.", "annotated other"),
            ("/*f*/ left.", "unread"),
            ("/*g*/ made.", "unread"),
            ("/*h*/ text.trim().", "unread"),
            ("/*i*/ inner.", "unread"),
            ("/*j*/ named.", "annotated self of Wave"),
        ] {
            let call = call_of(cx, source, before, "go");
            let read = match cx.receiver_type(call.call) {
                ReceiverType::<ReaderCx<'_>>::Annotated(written) => {
                    format!("annotated {}", read_written(cx, written))
                }
                ReceiverType::<ReaderCx<'_>>::Parameter(ty) => ty.to_string(),
                ReceiverType::<ReaderCx<'_>>::Unread => "unread".to_owned(),
            };
            assert_eq!(read, expected, "`{before}go()`");
        }
    });
}

// Property: a parameter of an impl is a type of it, and one of a function inside is not.
#[test]
fn an_impl_has_its_parameters() {
    let items = "
        pub trait Go { fn go(&self); }
        pub struct Holder<T, U>(pub T, pub U);
        impl<T, U> Go for Holder<T, U> {
            fn go(&self) { fn inside<V>(_value: V) {} inside(1_u8); }
        }";
    with_items(items, |cx, _| {
        let impl_did = impl_of(cx, "Go", "Holder<T, U>");
        let generics = cx.tcx.generics_of(impl_did);
        for (param, name) in std::iter::zip(&generics.own_params, ["T", "U"]) {
            let ty = cx
                .impl_param(impl_did, param.def_id)
                .expect("its parameter");
            assert_eq!(cx.type_param_name(ty).as_deref(), Some(name));
        }
        let inside = cx.tcx.hir_crate_items(()).definitions().find(|&item| {
            cx.tcx
                .opt_item_name(item.to_def_id())
                .is_some_and(|name| name.as_str() == "inside")
        });
        let inside = inside.expect("the function inside the impl").to_def_id();
        let of_inside = cx.tcx.generics_of(inside).own_params[0].def_id;
        assert_eq!(cx.impl_param(impl_did, of_inside), None);
    });
}

// Property: a type holds itself and each type that stands in it, at any depth and behind an alias
//   that it goes through. It does not hold another parameter, nor a type that holds it.
#[test]
fn a_type_holds_what_stands_in_it() {
    let items = "
        pub trait Go {}
        pub struct Scaled<T>(pub T);
        pub type Twice<T> = Scaled<Scaled<T>>;
        impl<T, U> Go for (Scaled<Vec<&'static T>>, Twice<U>, u8) {}
        impl<T, U> Go for Scaled<(T, fn(U) -> [bool; 2])> {}";
    with_items(items, |cx, _| {
        let impls: Vec<_> = cx.tcx.all_impls(trait_named(cx.tcx, "Go")).collect();
        assert_eq!(impls.len(), 2);
        for impl_did in impls {
            let ty = cx.impl_header(impl_did).self_type;
            let param = |index: usize| {
                let param = &cx.tcx.generics_of(impl_did).own_params[index];
                cx.impl_param(impl_did, param.def_id).expect("a parameter")
            };
            let (first, second) = (param(0), param(1));
            assert!(cx.holds_type(ty, ty));
            assert!(cx.holds_type(ty, first), "`{ty}` holds `{first}`");
            assert!(cx.holds_type(ty, second), "`{ty}` holds `{second}`");
            assert!(!cx.holds_type(first, second));
            assert!(!cx.holds_type(first, ty));
            assert!(!cx.holds_type(ty, cx.tcx.types.i128));
        }
    });
}

// Property: the arguments of a header are the types after the first one, which is the context in
//   the impl of a provider. A lifetime is left out, and a parameter of the impl reads as itself.
#[test]
fn the_arguments_of_a_header_come_after_the_context() {
    let items = "
        #[cgp_component(Greeter)]
        pub trait CanGreet { fn greet(&self); }
        #[cgp_component(Pairer)]
        pub trait CanPair<'a, A, B> { fn pair(&self, first: &'a A, second: B); }
        #[cgp_impl(new GreetHello)]
        impl Greeter { fn greet(&self) {} }
        #[cgp_impl(new PairList)]
        impl<'a, T: 'a> Pairer<'a, u8, Vec<T>> { fn pair(&self, _: &'a u8, _: Vec<T>) {} }";
    with_items(items, |cx, _| {
        let of = |trait_name, provider| {
            let found = cx.header_arguments(impl_of(cx, trait_name, provider));
            let texts = found.iter().map(ToString::to_string);
            texts.collect::<Vec<_>>()
        };
        assert_eq!(of("Greeter", "GreetHello"), [""; 0]);
        assert_eq!(of("Pairer", "PairList"), ["u8", "std::vec::Vec<T>"]);
    });
}

// Property: a function of a trait is found by its name, with whether it has a receiver, whatever
//   the trait is. The traits stand in the order of the source, also those of an inner module. A
//   constant and a type of that name are no functions. The traits of other crates come after those
//   of the program. The place of a trait is its header.
#[test]
fn the_functions_of_a_name_are_listed() {
    let items = "
        #[cgp_component(Greeter)]
        pub trait CanGreet { fn greet_now(&self); }
        pub mod inner { pub trait Zero { fn greet_now(&self); } pub trait Again { fn greet_now(); } }
        pub trait Plain { fn greet_now(); fn other(&self); fn clone_from(&self); }
        pub trait Typed { #[allow(non_camel_case_types)] type greet_now; }
        pub trait Fixed { #[allow(non_upper_case_globals)] const greet_now: u8; }";
    with_items(items, |cx, source| {
        let functions = cx.trait_functions("greet_now");
        let found: Vec<_> = functions
            .iter()
            .map(|found| {
                assert_eq!(cx.item_name(found.function), "greet_now");
                assert_eq!(cx.tcx.parent(found.function), found.trait_did);
                (cx.item_name(found.trait_did), found.has_receiver)
            })
            .collect();
        let expected = [
            ("CanGreet", true),
            ("Greeter", false),
            ("Zero", true),
            ("Again", false),
            ("Plain", false),
        ];
        assert_eq!(found, expected.map(|(name, has)| (name.to_owned(), has)));
        assert_eq!(cx.trait_functions("greet_never"), []);
        let also_foreign = cx.trait_functions("clone_from");
        let of: Vec<_> = also_foreign
            .iter()
            .map(|found| cx.item_name(found.trait_did))
            .collect();
        assert_eq!(of[0], "Plain");
        assert!(of[1..].iter().any(|name| name == "Clone"), "{of:?}");
        let header = cx.definition_span(trait_named(cx.tcx, "Plain"));
        assert_eq!(header, last_place_of(cx.tcx, source, "pub trait Plain"));
    });
}

// Property: a call fixes a parameter of the trait to the type of the argument that the function
//   declares with it. A parameter stays open when the argument cannot be read, holds a lifetime, or
//   stands for none. A receiver that the call writes is skipped on demand, and a leading argument
//   is given. A function that is passed on without a call leaves every parameter open.
#[test]
fn a_call_fixes_the_arguments_that_it_writes() {
    let items = "
        #[cgp_component(Pairer)]
        pub trait CanPair<A, B> { fn pair(&self, first: A, second: B); }
        pub struct Text;
        #[cgp_fn]
        #[uses(CanPair<A, B>)]
        pub fn call_all<A, B>(&self) {}
        #[cgp_impl(new PairInner<Inner>)]
        #[uses(CanPair<u8, bool>, CanPair<T, Vec<T>>, CanPair<u8, &'static str>)]
        #[use_provider(Inner: Pairer<T, u8>)]
        impl<Inner, T> Pairer<T, Vec<T>> {
            fn pair(&self, first: T, second: Vec<T>) {
                /*b*/ self.pair(1_u8, \"text\");
                /*c*/ self.pair(1, true);
                /*d*/ Self::pair(self, 1_u8, true);
                /*e*/ Inner::pair(self, first, 1_u8);
                let _passed: fn(&Self, T, u8) = /*f*/ Inner::pair;
                /*a*/ self.pair(second.into_iter().next().unwrap(), Vec::new());
            }
        }";
    with_items(items, |cx, source| {
        let functions = cx.trait_functions("pair");
        let function = |trait_name: &str| {
            let mut found = functions
                .iter()
                .filter(|found| cx.item_name(found.trait_did) == trait_name);
            found.next().expect("the trait has the function").function
        };
        let impl_did = impl_of(cx, "Pairer", "PairInner<Inner>");
        let header = cx.impl_header(impl_did);
        let context = header.first_argument.expect("the context");
        let params = &cx.tcx.generics_of(impl_did).own_params;
        let inner = params.iter().find(|param| param.name.as_str() == "Inner");
        let inner = cx.impl_param(impl_did, inner.expect("the parameter").def_id);
        let inner = inner.expect("a parameter of the impl");
        let fixed = |before: &str, leading: &[_], trait_name: &str, skip| {
            let call = call_of(cx, source, before, "pair").call;
            let found = cx.fixed_arguments(call, function(trait_name), leading, skip);
            let read = found.iter().map(|ty| ty.map(|ty| ty.to_string()));
            read.collect::<Vec<_>>()
        };
        let own = |name: &str| Some(name.to_owned());
        let consumer = "CanPair";
        assert_eq!(
            fixed("/*b*/ self.", &[context], consumer, true),
            [own("u8"), None]
        );
        assert_eq!(
            fixed("/*c*/ self.", &[context], consumer, true),
            [None, own("bool")]
        );
        assert_eq!(
            fixed("/*a*/ self.", &[context], consumer, true),
            [None, None]
        );
        // The receiver that the call writes stands at the place of the first argument.
        assert_eq!(
            fixed("/*d*/ Self::", &[context], consumer, true),
            [None, own("u8")]
        );
        assert_eq!(
            fixed("/*d*/ Self::", &[context], consumer, false),
            [own("u8"), own("bool")]
        );
        assert_eq!(
            fixed("/*e*/ Inner::", &[inner, context], "Pairer", false),
            [own("T"), own("u8")]
        );
        assert_eq!(
            fixed("/*f*/ Inner::", &[inner, context], "Pairer", false),
            [None, None]
        );
    });
}

// Property: a trait is in scope at a call when its module declares it or imports it, by any name,
//   without one, or through a glob, and when the function around the call imports it. The form of
//   the call does not matter: a method call, a call by a path, or a function that is passed on.
#[test]
fn a_trait_is_in_scope_where_the_program_imports_it() {
    for (import, inside, expected) in [
        ("", "", false),
        ("use super::one::CanGreet;", "", true),
        ("use super::one::CanGreet as Greets;", "", true),
        ("use super::one::CanGreet as _;", "", true),
        ("use super::one::*;", "", true),
        ("use super::two::CanGreet;", "", false),
        ("use super::one;", "", false),
        ("", "use super::one::CanGreet;", true),
    ] {
        let items = format!(
            "
            pub mod one {{ pub trait CanGreet {{ fn greet(&self); }} impl<T> CanGreet for T {{}} }}
            pub mod two {{ pub trait CanGreet {{ fn greet(&self); }} }}
            pub mod user {{
                {import}
                pub struct App;
                impl App {{ pub fn greet(&self) {{}} }}
                pub fn run(app: App) {{
                    {inside}
                    /*a*/ app.greet();
                    /*b*/ App::greet(&app);
                    let _: fn(&App) = /*c*/ App::greet;
                }}
            }}"
        )
        .replace("for T {}", "for T { fn greet(&self) {} }");
        with_items(&items, |cx, source| {
            let one = definition_of(cx.tcx, "one::CanGreet");
            for before in ["/*a*/ app.", "/*b*/ App::", "/*c*/ App::"] {
                let call = call_of(cx, source, before, "greet").call;
                assert_eq!(
                    cx.is_in_scope_at(one, call),
                    expected,
                    "`{import}`, `{inside}`, {before}"
                );
            }
        });
    }
    let own = "
        pub trait CanGreet { fn greet(&self); }
        impl CanGreet for u8 { fn greet(&self) {} }
        pub fn run() { /*a*/ 1_u8.greet(); }";
    with_items(own, |cx, source| {
        let call = call_of(cx, source, "/*a*/ 1_u8.", "greet").call;
        assert!(cx.is_in_scope_at(trait_named(cx.tcx, "CanGreet"), call));
    });
}

// Property: a bound has the trait and its arguments without their paths, with the name of each
//   parameter that is not given, and without the last arguments that equal their defaults.
#[test]
fn a_bound_is_printed_as_an_attribute_writes_it() {
    let items = "
        pub mod kinds { pub struct Text; pub trait Show<A, B = A, C = u8> {} pub trait Plain {} }";
    with_items(items, |cx, _| {
        let types = &cx.tcx.types;
        let text = cx
            .tcx
            .type_of(definition_of(cx.tcx, "kinds::Text"))
            .skip_binder();
        let show = trait_named(cx.tcx, "Show");
        for (arguments, expected) in [
            (
                [Some(types.u8), Some(types.bool), Some(types.u16)],
                "Show<u8, bool, u16>",
            ),
            ([Some(types.u8), Some(types.u8), Some(types.u8)], "Show<u8>"),
            (
                [Some(types.u8), Some(types.u8), Some(types.u16)],
                "Show<u8, u8, u16>",
            ),
            ([Some(text), None, Some(types.u8)], "Show<Text, B>"),
            ([None, None, None], "Show<A, B, C>"),
        ] {
            assert_eq!(cx.print_trait_bound(show, None, &arguments), expected);
        }
        assert_eq!(
            cx.print_trait_bound(trait_named(cx.tcx, "Plain"), None, &[]),
            "Plain"
        );
        // A given name stands in place of the trait's, and leaves the arguments.
        let pair = [Some(types.u8), Some(text), Some(types.u8)];
        assert_eq!(
            cx.print_trait_bound(show, Some("Shown"), &pair),
            "Shown<u8, Text>"
        );
        let plain = trait_named(cx.tcx, "Plain");
        assert_eq!(cx.print_trait_bound(plain, Some("Simple"), &[]), "Simple");
    });
}

// Property: the trait of a function with a dependency is a blanket trait, and so are both traits of
//   a component. A trait with an impl for one type is none, and neither is one whose impl for every
//   type asks for nothing of CGP.
#[test]
fn a_blanket_trait_is_told_from_a_plain_one() {
    let items = "
        #[cgp_component(Greeter)]
        pub trait CanGreet { fn greet(&self); }
        #[cgp_fn]
        #[uses(CanGreet)]
        pub fn wave(&self) {}
        pub trait Go {}
        impl<T: Clone> Go for T {}
        pub trait Stay {}
        impl Stay for u8 {}";
    with_items(items, |cx, _| {
        for (name, expected) in [
            ("Wave", true),
            ("CanGreet", true),
            ("Greeter", true),
            ("Go", false),
            ("Stay", false),
        ] {
            let trait_did = trait_named(cx.tcx, name);
            assert_eq!(cx.is_blanket_trait(trait_did), expected, "`{name}`");
        }
    });
}
