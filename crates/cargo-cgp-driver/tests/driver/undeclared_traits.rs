//! The questions on the calls of a body and on the traits that they mean, answered by the
//! compiler's context.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_driver::resolve::cache::ResolveCache;
use cargo_cgp_facts::{
    BodyCall, CanListBodyCalls as _, CanListBoundedTypes as _, CanListTraitParams as _,
    CanLocateDefinition as _, CanNameItem as _, CanReadImplHeader as _, CanReadSourceText as _,
    WrittenType,
};
use cargo_cgp_rustc_testing::with_tcx;
use cargo_cgp_undeclared_traits::{
    CanFindImplParam as _, CanListTraitFunctions as _, CanNameTypeParam as _,
    CanPrintTraitBound as _, CanReadFixedArguments as _, CanReadReceiverType as _,
    CanRecognizeBlanketTrait as _, ReceiverType,
};
use rustc_hir::def_id::DefId;

use crate::driver::subject::{trait_named, with_subject};
use crate::driver::wiring_names::{definition, place};

/// Compile `items` and run `check` with the compiler's context and the whole source.
pub fn with_items(items: &str, check: impl for<'a, 'tcx> FnOnce(RustcCx<'a, 'tcx>, &str) + Send) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_tcx(&source, |tcx| {
        let cache = ResolveCache::default();
        check(RustcCx { tcx, cache: &cache }, &source);
    });
}

/// The calls whose function's name is the last `name` in `source` that `before` stands before.
fn calls_of<'a, 'tcx>(
    cx: RustcCx<'a, 'tcx>,
    source: &str,
    before: &str,
    name: &str,
) -> Vec<BodyCall<RustcCx<'a, 'tcx>>> {
    let whole = place(cx, source, &format!("{before}{name}"));
    let start = whole.hi() - rustc_span::BytePos(u32::try_from(name.len()).expect("a short name"));
    cx.body_calls_at(whole.with_lo(start))
}

/// The one call of `name` after `before`.
fn call_of<'a, 'tcx>(
    cx: RustcCx<'a, 'tcx>,
    source: &str,
    before: &str,
    name: &str,
) -> BodyCall<RustcCx<'a, 'tcx>> {
    let mut calls = calls_of(cx, source, before, name);
    assert_eq!(calls.len(), 1, "one call of `{name}` after `{before}`");
    calls.remove(0)
}

/// The impl of the trait named `trait_name` in the program for a type whose text is `for_type`.
pub fn impl_of(cx: RustcCx<'_, '_>, trait_name: &str, for_type: &str) -> DefId {
    let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, trait_name));
    let found = impls.find(|&impl_did| {
        impl_did.is_local() && cx.tcx.type_of(impl_did).skip_binder().to_string() == for_type
    });
    found.unwrap_or_else(|| panic!("no impl of `{trait_name}` is for `{for_type}`"))
}

/// What `written` names, with the name of a parameter or of the trait of an impl.
fn read_written<'a, 'tcx>(
    cx: RustcCx<'a, 'tcx>,
    written: WrittenType<RustcCx<'a, 'tcx>>,
) -> String {
    match written {
        WrittenType::<RustcCx<'_, '_>>::Param(param) => format!("param {}", cx.item_name(param)),
        WrittenType::<RustcCx<'_, '_>>::ImplSelf(impl_did) => {
            let header = cx.impl_header(impl_did);
            format!("self of {}", cx.item_name(header.trait_did))
        }
        WrittenType::<RustcCx<'_, '_>>::Definition => "definition".to_owned(),
        WrittenType::<RustcCx<'_, '_>>::Other => "other".to_owned(),
    }
}

/// A component, and a provider and a function whose bodies hold the calls of the tests.
const SHOP: &str = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self, count: u8) -> u8; }
    pub struct Text;
    impl Text { pub fn new(_count: u8) -> Text { Text } }
    pub trait Make { fn make(_count: u8) {} }
    impl<T> Make for T {}
    pub fn free(_count: u8) {}
    macro_rules! greet_twice {
        ($context:ident, $name:ident) => {{
            let first = $context.$name(1);
            first + $context.$name($context.$name(3))
        }};
    }
";

// Property: a call is found by the bytes of its function's name alone, as a method's or through a
//   type, with that type and the trait impl around it. A call by a plain path, one of a variable,
//   and a function without a call are none.
#[test]
fn a_call_is_found_by_the_name_of_its_function() {
    let items = format!(
        "{SHOP}
        #[cgp_impl(new GreetInner<Inner>)]
        #[uses(CanGreet)]
        #[use_provider(Inner: Greeter)]
        impl<Inner> Greeter {{
            fn greet(&self, count: u8) -> u8 {{
                Inner::greet(self, count);
                Self::greet(self, count);
                self.greet(Self::make_one(count));
                Text::new(count);
                <u8>::make(count);
                <Vec<u8> as Make>::make(count);
                free(count);
                let held = free;
                held(count);
                let _passed = Self::make_one;
                count
            }}
        }}
        pub trait MakeOne {{ fn make_one(count: u8) -> u8 {{ count }} }}
        impl<T> MakeOne for T {{}}
        #[cgp_fn]
        #[uses(CanGreet)]
        pub fn wave(&self) -> u8 {{ let wave = Self::greet(self, 2); wave }}
        pub fn outside(text: &str) {{ text.trim(); }}"
    );
    with_items(&items, |cx, source| {
        let read = |before: &str, name: &str| {
            let calls = calls_of(cx, source, before, name);
            let read = calls.into_iter().map(|call| {
                assert_eq!(call.function, name);
                let qualifier = call.qualifier.map(|written| read_written(cx, written));
                let of_trait = call.impl_did.map(|impl_did| {
                    let header = cx.impl_header(impl_did);
                    cx.item_name(header.trait_did)
                });
                (qualifier, of_trait)
            });
            read.collect::<Vec<_>>()
        };
        let greeter = || Some("Greeter".to_owned());
        let through = |qualifier: &str| vec![(Some(qualifier.to_owned()), greeter())];
        assert_eq!(read("Inner::", "greet"), through("param Inner"));
        assert_eq!(
            read("Self::greet(self, count);\n                self.", "greet"),
            [(None, greeter())]
        );
        assert_eq!(
            read("self.greet(Self::", "make_one"),
            through("param __Context__")
        );
        assert_eq!(read("Text::", "new"), through("definition"));
        assert_eq!(read("<u8>::", "make"), through("other"));
        let wave = Some("Wave".to_owned());
        let of_wave = (Some("self of Wave".to_owned()), wave);
        assert_eq!(read("let wave = Self::", "greet"), [of_wave]);
        assert_eq!(read("text.", "trim"), [(None, None)]);
        for (before, name) in [
            ("<Vec<u8> as Make>::", "make"),
            ("(count);\n                ", "free"),
            ("let held = free;\n                ", "held"),
            ("let _passed = Self::", "make_one"),
        ] {
            assert_eq!(read(before, name), [], "`{before}{name}`");
        }
    });
}

// Property: the calls that a macro writes at one place are listed in the order of the bodies, an
//   outer call before the ones in its arguments.
#[test]
fn the_calls_at_one_place_stand_in_order() {
    let items = format!(
        "{SHOP}
        #[cgp_fn]
        #[uses(CanGreet)]
        pub fn wave(&self) -> u8 {{ greet_twice!(self, greet) }}"
    );
    with_items(&items, |cx, source| {
        let calls = calls_of(cx, source, "greet_twice!(self, ", "greet");
        let starts: Vec<_> = calls
            .iter()
            .map(|call| {
                let span = cx.tcx.hir_expect_expr(call.call).span;
                cx.source_text(span).expect("the call has a source")
            })
            .collect();
        assert_eq!(
            starts,
            [
                "$context.$name(1)",
                "$context.$name($context.$name(3))",
                "$context.$name(3)",
            ]
        );
    });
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
                /*j*/ String::go(&made);
            }
        }
        #[cgp_fn]
        pub fn wave(&self) {
            let named: &Self = self;
            /*k*/ named.go();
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
            ("/*k*/ named.", "annotated self of Wave"),
        ] {
            let call = call_of(cx, source, before, "go");
            let read = match cx.receiver_type(call.call) {
                ReceiverType::<RustcCx<'_, '_>>::Annotated(written) => {
                    format!("annotated {}", read_written(cx, written))
                }
                ReceiverType::<RustcCx<'_, '_>>::Parameter(ty) => ty.to_string(),
                ReceiverType::<RustcCx<'_, '_>>::Unread => "unread".to_owned(),
            };
            assert_eq!(read, expected, "`{before}go()`");
        }
    });
}

// Property: the header of an impl has its trait, the type that it is for, and the first type among
//   the arguments of the trait, after its lifetimes and constants.
#[test]
fn a_header_has_the_first_type_of_its_trait() {
    let items = "
        #[cgp_component(PageReader)]
        pub trait CanRead<'a, T> { fn read(&self, from: &'a T); }
        #[cgp_impl(new ReadNothing)]
        impl<'a, T> PageReader<'a, T> { fn read(&self, _from: &'a T) {} }
        pub trait Sized2<const N: usize, T> {}
        impl Sized2<3, u16> for u8 {}
        pub trait Plain<'a> {}
        impl Plain<'static> for u8 {}";
    with_items(items, |cx, _| {
        for (trait_name, for_type, first) in [
            ("PageReader", "ReadNothing", Some("__Context__")),
            ("Sized2", "u8", Some("u16")),
            ("Plain", "u8", None),
        ] {
            let header = cx.impl_header(impl_of(cx, trait_name, for_type));
            assert_eq!(cx.item_name(header.trait_did), trait_name);
            assert_eq!(header.self_type.to_string(), for_type);
            let found = header.first_argument.map(|ty| ty.to_string());
            assert_eq!(found.as_deref(), first, "`{trait_name}`");
        }
    });
}

// Property: the types that an impl bounds by a trait are listed whatever the arguments of the
//   bound, once for each bound, and bounds by another trait are left out. A parameter of the impl
//   is a type of it, and one of a function inside is not.
#[test]
fn an_impl_has_its_bounds_and_its_parameters() {
    let items = "
        pub trait Take<A> {}
        pub trait Go { fn go(&self); }
        pub struct Holder<T, U>(pub T, pub U);
        pub struct Other<U>(pub U);
        impl<T: Take<u8> + Take<u16> + Clone, U> Go for Holder<T, U> where Other<U>: Take<T> {
            fn go(&self) { fn inside<V>(_value: V) {} inside(1_u8); }
        }";
    with_items(items, |cx, _| {
        let impl_did = impl_of(cx, "Go", "Holder<T, U>");
        let bounded = |trait_name: &str| {
            let types = cx.types_bounded_by(impl_did, trait_named(cx.tcx, trait_name));
            types.iter().map(ToString::to_string).collect::<Vec<_>>()
        };
        assert_eq!(bounded("Take"), ["T", "T", "Other<U>"]);
        assert_eq!(bounded("Clone"), ["T"]);
        assert_eq!(bounded("Go"), [""; 0]);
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

// Property: a type has the name of a parameter exactly when it is one by itself.
#[test]
fn only_a_type_parameter_has_the_name_of_one() {
    for (alias, name) in [
        ("Subject<T> = T", Some("T")),
        ("Subject<T> = Vec<T>", None),
        ("Subject<'a, T> = &'a T", None),
        ("Subject = u8", None),
    ] {
        with_subject("", alias, |cx, ty, _| {
            assert_eq!(cx.type_param_name(ty).as_deref(), name, "`{alias}`");
        });
    }
}

// Property: a blanket trait is one with an impl for a type parameter whose bounds lead to CGP, by
//   one of its crates, by a consumer trait, or by another blanket trait within four steps. Both
//   traits of a component count, and a trait of CGP's crates does not.
#[test]
fn a_blanket_trait_is_known_by_its_bounds() {
    let items = "
        #[cgp_component(Greeter)]
        pub trait CanGreet { fn greet(&self); }
        #[cgp_fn] pub fn step_one(&self, #[implicit] name: &str) -> usize { name.len() }
        #[cgp_fn] #[uses(CanGreet)] pub fn by_consumer(&self) { self.greet(); }
        #[cgp_fn] #[uses(StepOne)] pub fn step_two(&self) {}
        #[cgp_fn] #[uses(StepTwo)] pub fn step_three(&self) {}
        #[cgp_fn] #[uses(StepThree)] pub fn step_four(&self) {}
        #[cgp_fn] #[uses(StepFour)] pub fn step_five(&self) {}
        #[cgp_fn] pub fn needs_nothing(&self) {}
        pub trait Plain {}
        impl<T: Clone> Plain for T {}
        pub trait ForOne {}
        impl ForOne for u8 {}
        pub struct Shop;
        impl CanGreet for Shop { fn greet(&self) {} }
        pub trait ForOutput {}
        impl ForOutput for <u8 as std::ops::Add>::Output where Shop: CanGreet {}";
    with_items(items, |cx, _| {
        for (name, expected) in [
            ("StepOne", true),
            ("ByConsumer", true),
            ("StepTwo", true),
            ("StepFour", true),
            ("StepFive", false),
            ("NeedsNothing", false),
            ("Plain", false),
            ("ForOne", false),
            ("ForOutput", true),
            ("CanGreet", true),
            ("Greeter", true),
            ("CanUpcast", false),
        ] {
            let trait_did = trait_named(cx.tcx, name);
            assert_eq!(cx.is_blanket_trait(trait_did), expected, "`{name}`");
        }
    });
}

// Property: a function of a trait is found by its name, with whether it has a receiver, whatever
//   the trait is. The traits stand in the order of the source, also those of an inner module. A
//   constant and a type of that name are no functions. The place of a trait is its header.
#[test]
fn the_functions_of_a_name_are_listed() {
    let items = "
        #[cgp_component(Greeter)]
        pub trait CanGreet { fn greet_now(&self); }
        pub mod inner { pub trait Zero { fn greet_now(&self); } pub trait Again { fn greet_now(); } }
        pub trait Plain { fn greet_now(); fn other(&self); }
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
        let header = cx.definition_span(trait_named(cx.tcx, "Plain"));
        assert_eq!(header, place(cx, source, "pub trait Plain"));
    });
}

// Property: the parameters of a trait are those after `Self`, in the declared order with the
//   lifetimes first, and each says whether it is a type.
#[test]
fn the_parameters_of_a_trait_are_listed() {
    let items = "pub trait Mixed<'a, const N: usize, T> { fn go(&self, from: &'a T); }
                 pub trait Plain {}";
    with_items(items, |cx, _| {
        let params = cx.trait_params(trait_named(cx.tcx, "Mixed"));
        let read: Vec<_> = params
            .iter()
            .map(|param| (param.name.as_str(), param.is_type))
            .collect();
        assert_eq!(read, [("'a", false), ("N", false), ("T", true)]);
        assert_eq!(cx.trait_params(trait_named(cx.tcx, "Plain")), []);
    });
}

// Property: a call fixes a parameter of the trait to the type of the argument that the function
//   declares with it. A parameter stays open when the argument cannot be read, holds a lifetime, or
//   stands for none. A receiver that the call writes is skipped on demand, and a leading argument
//   is given.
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
        let text = cx.tcx.type_of(definition(cx, "kinds::Text")).skip_binder();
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
            assert_eq!(cx.print_trait_bound(show, &arguments), expected);
        }
        assert_eq!(
            cx.print_trait_bound(trait_named(cx.tcx, "Plain"), &[]),
            "Plain"
        );
    });
}
