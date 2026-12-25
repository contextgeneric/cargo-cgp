//! The questions on a getter's owned return, answered by the compiler's context.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_facts::CanNameItem as _;
use cargo_cgp_getters::{CanCheckCopy as _, CanListCopiedReturns as _};
use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_testing::last_place_of;
use rustc_span::Span;

use crate::driver::subject::with_subject;
use crate::driver::undeclared_traits::with_items;

/// Getters, and calls of `copy_value` that no getter macro writes.
const SHOP: &str = "
    use cgp::core::field::functions::copy_value;
    /*a*/ #[cgp_auto_getter]
    pub trait HasSize {
        fn width(&self) -> u8;
        fn name(&self) -> &str;
        fn height(&self) -> Option<u16>;
    }
    /*b*/ #[cgp_auto_getter]
    pub trait HasDepth { fn depth(&self) -> u32; }
    /*c*/ #[cgp_getter]
    pub trait HasAge { fn age(&self) -> u64; }
    macro_rules! two_getters {
        () => {
            #[cgp_auto_getter]
            pub trait HasLeft { fn left(&self) -> u8; }
            #[cgp_auto_getter]
            pub trait HasRight { fn right(&self) -> u16; }
        };
    }
    /*d*/ two_getters!();
    macro_rules! copied { ($value:expr) => { copy_value($value) }; }
    macro_rules! copied_twice { ($value:expr) => { { copy_value($value); copy_value($value) } }; }
    pub trait Hold<T> {
        fn given(&self) -> u8 { /*e*/ copied!(&1_u8) }
        fn held(&self) -> T;
        fn lent<'a>(&self, value: &'a u8) -> &'a u8;
        fn kept<'a>(&self, value: &'a u8) -> &'a u8 where 'a: 'a;
        fn twice(&self) -> u8;
        fn inside(&self) -> u8;
    }
    impl<T: Copy> Hold<T> for (T, u8) {
        fn held(&self) -> T { /*f*/ copied!(&self.0) }
        fn lent<'a>(&self, value: &'a u8) -> &'a u8 { /*g*/ copied!(&value) }
        fn kept<'a>(&self, value: &'a u8) -> &'a u8 where 'a: 'a { /*m*/ copied!(&value) }
        fn twice(&self) -> u8 { /*h*/ copied_twice!(&self.1) }
        fn inside(&self) -> u8 {
            let run = || /*i*/ copied!(&2_u8);
            fn nested() -> u8 { /*j*/ copied!(&3_u8) }
            run() + nested()
        }
    }
    impl Hold<u8> for bool {
        fn held(&self) -> u8 { copy_value(&4_u8) }
        fn lent<'a>(&self, value: &'a u8) -> &'a u8 { value }
        fn kept<'a>(&self, value: &'a u8) -> &'a u8 where 'a: 'a { value }
        fn twice(&self) -> u8 { 5 }
        fn inside(&self) -> u8 { 6 }
    }
    pub fn free() -> u8 { /*k*/ copied!(&7_u8) }
    pub struct Own;
    impl Own { pub fn own(&self) -> u8 { /*l*/ copied!(&8_u8) } }";

/// A place in what the macro call at the last `text` wrote.
fn written_by(cx: RustcCx<'_, '_>, source: &str, text: &str) -> Span {
    let call = last_place_of(cx.tcx, source, text);
    let mut spans = local_body_exprs(cx.tcx).map(|expr| expr.span);
    spans
        .find(|span| {
            let outermost = span.source_callsite();
            span.from_expansion() && call.contains(outermost.with_ctxt(call.ctxt()))
        })
        .unwrap_or_else(|| panic!("`{text}` writes an expression"))
}

/// Check the methods that copy their return in what the macro call at `text` wrote, each with the
/// type of its return.
fn check(text: &str, expected: &[(&str, Option<&str>)]) {
    with_items(SHOP, |cx, source| {
        let caret = written_by(cx, source, text);
        let found: Vec<_> = cx
            .copied_returns_at(caret)
            .into_iter()
            .map(|copied| {
                let ty = copied.return_ty.map(|ty| ty.to_string());
                (cx.item_name(copied.method), ty)
            })
            .collect();
        let expected = expected
            .iter()
            .map(|(name, ty)| ((*name).to_owned(), ty.map(str::to_owned)));
        assert_eq!(found, expected.collect::<Vec<_>>(), "`{text}`");
    });
}

// Property: the getters of the macro call behind the caret are listed when they return an owned
//   value, in the order of the trait, and those of another call are not. One that lends its field
//   copies nothing. A getter that the macro writes in several impls is listed for each. The getters
//   of both traits that one macro writes stand together.
#[test]
fn the_getters_of_a_macro_call_are_listed() {
    let size = [
        ("width", Some("u8")),
        ("height", Some("std::option::Option<u16>")),
    ];
    check("/*a*/ #[cgp_auto_getter]", &size);
    check("/*b*/ #[cgp_auto_getter]", &[("depth", Some("u32"))]);
    // The macro writes the copy in three impls of the trait, one for each provider of the getter.
    check("/*c*/ #[cgp_getter]", &[("age", Some("u64")); 3]);
    let both = [("left", Some("u8")), ("right", Some("u16"))];
    check("/*d*/ two_getters!()", &both);
}

// Property: a call of `copy_value` that another macro writes counts by the method around it in an
//   impl of a trait, with the type that the trait declares, once for each call. A type over a
//   lifetime that a call chooses is left open, and one over a lifetime that the method's `where`
//   clause names is not. A call in the default that a trait gives does not count.
#[test]
fn a_copy_counts_by_the_method_around_it() {
    check("/*e*/ copied!(&1_u8)", &[]);
    check("/*f*/ copied!(&self.0)", &[("held", Some("T"))]);
    check("/*g*/ copied!(&value)", &[("lent", None)]);
    check("/*m*/ copied!(&value)", &[("kept", Some("&'a u8"))]);
    let twice = [("twice", Some("u8")), ("twice", Some("u8"))];
    check("/*h*/ copied_twice!(&self.1)", &twice);
}

// Property: a call in a closure or a function inside a method, and one in a function of no trait,
//   is no copy of a method's return. Without a macro behind the caret, there is none either.
#[test]
fn a_copy_elsewhere_is_no_return() {
    for text in [
        "/*i*/ copied!(&2_u8)",
        "/*j*/ copied!(&3_u8)",
        "/*k*/ copied!(&7_u8)",
        "/*l*/ copied!(&8_u8)",
    ] {
        check(text, &[]);
    }
    with_items(SHOP, |cx, source| {
        let by_hand = last_place_of(cx.tcx, source, "copy_value(&4_u8)");
        assert_eq!(cx.copied_returns_at(by_hand), []);
    });
}

// Property: a type is `Copy` when its impls say so, whatever its lifetimes are, and a type
//   parameter is not.
#[test]
fn a_type_is_copy_by_its_impls() {
    let items = "pub struct Text; #[derive(Clone, Copy)] pub struct Id<T>(pub T);
                 #[derive(Clone)] pub struct Lent<'a>(pub &'a str);
                 impl Copy for Lent<'static> {}";
    for (alias, expected) in [
        ("Subject = u8", true),
        ("Subject = (u8, Id<bool>)", true),
        ("Subject = &'static str", true),
        ("Subject<'a> = Lent<'a>", true),
        ("Subject = <Vec<u8> as IntoIterator>::Item", true),
        ("Subject = String", false),
        ("Subject = Option<String>", false),
        ("Subject = Id<Text>", false),
        ("Subject = Text", false),
        ("Subject<T> = T", false),
        ("Subject<T> = Id<T>", false),
    ] {
        with_subject(items, alias, |cx, ty, _| {
            assert_eq!(cx.is_copy(ty), expected, "`{alias}`");
        });
    }
}
