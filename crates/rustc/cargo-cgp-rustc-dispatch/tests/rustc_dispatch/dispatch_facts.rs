//! What the compiler's context answers about the payload of a dispatched variant.

use cargo_cgp_dispatch::{
    CanCheckVariant as _, CanFindPayloadImpl as _, CanRecognizeLocalPayload as _,
    CanRecognizeUseContext as _,
};

use crate::rustc_dispatch::support::{trait_named, with_subject};

// Property: exactly the `UseContext` of CGP stands for the context.
#[test]
fn only_the_use_context_of_cgp_stands_for_the_context() {
    let items = "pub mod own { pub struct UseContext; }\npub struct App;";
    for (ty, expected) in [
        ("cgp::core::component::UseContext", true),
        ("own::UseContext", false),
        ("App", false),
        ("&'static cgp::core::component::UseContext", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, ty, _| {
            assert_eq!(cx.is_use_context(ty), expected, "`{ty}`");
        });
    }
}

// Property: an impl counts for every type of the kind that it is written for: a struct with other
//   arguments, or a built-in type of the same form. One for a type parameter counts for none.
#[test]
fn an_impl_counts_for_the_kind_of_its_type() {
    let items = "pub trait IsPriced {}\n\
                 pub trait IsMarked {}\n\
                 pub struct Tagged<T>(pub T);\n\
                 pub struct Coin;\n\
                 impl IsPriced for Tagged<u8> {}\n\
                 impl IsPriced for &'static u8 {}\n\
                 impl IsPriced for (u8, u8) {}\n\
                 impl IsPriced for u16 {}\n\
                 impl IsMarked for Coin {}\n\
                 impl<T: IsMarked> IsPriced for T {}\n\
                 pub trait HasUnit { type Unit; }\n\
                 impl HasUnit for Coin { type Unit = u16; }";
    for (alias, expected) in [
        ("Subject = Tagged<u8>", true),
        ("Subject = Tagged<Coin>", true),
        ("Subject = &'static Coin", true),
        ("Subject = &'static mut u8", false),
        ("Subject = (Coin, Coin)", true),
        ("Subject = (u8, u8, u8)", false),
        ("Subject = u16", true),
        ("Subject = u8", false),
        ("Subject = Coin", false),
        ("Subject<T> = T", false),
        ("Subject = <Coin as HasUnit>::Unit", false),
    ] {
        with_subject(items, alias, |cx, ty, _| {
            let priced = trait_named(cx.tcx, "IsPriced");
            assert_eq!(cx.payload_has_impl_of(priced, ty), expected, "`{alias}`");
        });
    }
}

// Property: exactly an enum declares a variant, by its own name, whichever crate defines the enum.
#[test]
fn only_an_enum_declares_a_variant() {
    let items = "pub enum Shape { Circle(u8), Empty }\n\
                 pub struct Circle { pub width: u8 }\n\
                 pub union Bits { pub byte: u8 }";
    for (ty, variant, expected) in [
        ("Shape", "Circle", true),
        ("Shape", "Empty", true),
        ("Shape", "circle", false),
        ("Shape", "Square", false),
        ("Option<u8>", "Some", true),
        ("Circle", "Circle", false),
        ("Circle", "width", false),
        ("Bits", "byte", false),
        ("&'static Shape", "Circle", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, ty, _| {
            let found = cx.declares_variant(ty, variant);
            assert_eq!(found, expected, "`{variant}` of `{ty}`");
        });
    }
}

// Property: a payload is local when it is a type that this crate defines, or an object of one of
//   its traits, also behind a reference and inside `Box` or `Pin` at any depth. Another container
//   of one is not.
#[test]
fn a_payload_is_local_by_the_type_that_it_holds() {
    let items = "use std::pin::Pin;\n\
                 pub struct Square;\n\
                 pub struct Tagged<T>(pub T);\n\
                 pub trait Draw {}\n\
                 pub union Bits { pub byte: u8 }";
    for (ty, expected) in [
        ("Square", true),
        ("Tagged<String>", true),
        ("Bits", true),
        ("Box<Square>", true),
        ("Pin<Box<Square>>", true),
        ("Box<String>", false),
        ("Vec<Square>", false),
        ("&'static Square", true),
        ("&'static mut Square", true),
        ("Pin<&'static Square>", true),
        ("&'static String", false),
        ("Box<dyn Draw>", true),
        ("Box<dyn std::fmt::Display>", false),
        ("Vec<&'static Square>", false),
        ("(Square,)", false),
        ("u8", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(cx.is_local_payload(subject), expected, "`{ty}`");
        });
    }
}
