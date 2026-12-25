//! The three ways to print a type on the compiler's context, over types that the compiler built.

use cargo_cgp_facts::{CanPrintTy as _, CanPrintTyByOwnName as _, CanPrintTyWithLifetimes as _};
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_keys::support::with_subject;

// Property: a type prints as the compiler prints it, a list included, without its lifetimes.
#[test]
fn a_printed_type_keeps_the_compilers_form() {
    for (ty, expected) in [
        ("UseType<Coin>", "UseType<Coin>"),
        ("Product![Coin]", "Cons<Coin, Nil>"),
        ("&'static Coin", "&Coin"),
    ] {
        with_subject(
            "pub struct Coin;",
            &format!("Subject = {ty}"),
            |cx, subject, _| {
                let printed = with_forced_trimmed_paths!(cx.print_ty(subject));
                assert_eq!(printed, expected, "printing `{ty}`");
            },
        );
    }
}

// Property: a type prints by its own name without the caller's help, and two types of one name read
//   alike. A lifetime stays as an argument, and a reference prints without its own.
#[test]
fn a_type_prints_by_its_own_name() {
    let items = "pub mod bank { pub struct Coin; }\n\
                 pub mod shop { pub struct Coin; }";
    for (ty, expected) in [
        ("bank::Coin", "Coin"),
        ("shop::Coin", "Coin"),
        ("Vec<shop::Coin>", "Vec<Coin>"),
        ("&'static bank::Coin", "&Coin"),
        ("cgp::core::field::types::Life<'static>", "Life<'static>"),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(cx.print_ty_by_own_name(subject), expected, "`{ty}`");
        });
    }
}

// Property: a type prints with each of its lifetimes, that of a reference included, at any depth.
#[test]
fn a_type_prints_with_its_lifetimes() {
    let items = "pub struct Borrowed<'a>(pub &'a str);";
    for ty in [
        "&'static str",
        "Borrowed<'static>",
        "(Borrowed<'static>, &'static u8)",
        "u8",
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, found, _| {
            assert_eq!(cx.print_ty_with_lifetimes(found), ty);
        });
    }
}
