//! The calls at a place and what they are written on, answered by the compiler's context.

use cargo_cgp_facts::{
    BodyCall, CanListBodyCalls as _, CanNameItem as _, CanReadImplHeader as _,
    CanReadSourceText as _, WrittenType,
};
use cargo_cgp_rustc_testing::last_place_of;

use crate::rustc_bodies::support::{ReaderCx, with_items};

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
//   type, with that type and the trait impl around it. A function that is passed on through its
//   type is found like a call, and so is a constant. A call by a plain path and one of a variable
//   are none.
// Concern: the path that a call calls is an expression of its own, and could be listed again.
// Handled: each call through a type is found once.
#[test]
fn a_call_is_found_by_the_name_of_its_function() {
    let items = format!(
        "{SHOP}
        #[cgp_impl(new GreetInner<Inner>)]
        #[uses(CanGreet)]
        #[use_provider(Inner: Greeter)]
        impl<Inner: OneGreeting> Greeter {{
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
                [count].map(Inner::one_greeting);
                count + u8::MAX
            }}
        }}
        pub trait OneGreeting {{ fn one_greeting(count: u8) -> u8; }}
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
        assert_eq!(
            read("let _passed = Self::", "make_one"),
            through("param __Context__")
        );
        assert_eq!(
            read("[count].map(Inner::", "one_greeting"),
            through("param Inner")
        );
        assert_eq!(read("u8::", "MAX"), through("other"));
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
        ] {
            assert_eq!(read(before, name), [], "`{before}{name}`");
        }
    });
}

// Property: a call is in the trait impl whose function holds it, also inside a closure, an `async`
//   block, or a constant's block. A call in an item inside that function is in none, and neither is
//   one in an inherent impl.
// Concern: a function inside a method can declare a parameter with the name of one of the impl's,
//   and a decision that compares names would take it for that one.
// Handled: such a call has no impl.
#[test]
fn a_call_is_in_the_impl_whose_function_holds_it() {
    let items = format!(
        "{SHOP}
        #[cgp_impl(new GreetDeep)]
        #[uses(CanGreet)]
        impl Greeter {{
            fn greet(&self, count: u8) -> u8 {{
                fn inside<T: Trimmed>(text: &T) {{ /*a*/ text.trimmed(); let _ = || /*b*/ text.trimmed(); }}
                inside(&1_u8);
                let run = |one: u8| {{ let _ = async move {{ /*c*/ one.trimmed() }}; }};
                run(count);
                const {{ /*d*/ u8::MAX }}
            }}
        }}
        pub trait Trimmed {{ fn trimmed(&self) {{}} }}
        impl Trimmed for u8 {{}}
        impl Text {{ pub fn go(&self) {{ let one = 1_u8; /*e*/ one.trimmed(); }} }}"
    );
    with_items(&items, |cx, source| {
        for (before, name, expected) in [
            ("/*a*/ text.", "trimmed", None),
            ("/*b*/ text.", "trimmed", None),
            ("/*c*/ one.", "trimmed", Some("Greeter")),
            ("/*d*/ u8::", "MAX", Some("Greeter")),
            ("/*e*/ one.", "trimmed", None),
        ] {
            let calls = calls_of(cx, source, before, name);
            assert_eq!(calls.len(), 1, "`{before}{name}`");
            let of_trait = calls[0].impl_did.map(|impl_did| {
                let header = cx.impl_header(impl_did);
                cx.item_name(header.trait_did)
            });
            assert_eq!(of_trait.as_deref(), expected, "`{before}{name}`");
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
