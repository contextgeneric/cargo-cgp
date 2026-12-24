//! `CanRenderTy`, `CanPrintTy`, and `CanPrintTyByOwnName` on the compiler's context, over types
//! that the compiler built.

use cargo_cgp_facts::{CanPrintTy as _, CanPrintTyByOwnName as _, CanRenderTy as _};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, Ty};

use crate::driver::subject::with_subject;

/// Check how the compiler's context writes the type of `alias`.
fn check_rendered(alias: &str, expected: &str) {
    with_subject("pub struct Coin;", alias, |cx, ty, _| {
        let rendered = with_forced_trimmed_paths!(cx.render_ty(ty));
        assert_eq!(rendered, expected, "writing `{alias}`");
    });
}

// Property: a list of types reads as the macro that writes it, and so do the elements of a list and
//   of a tuple.
#[test]
fn a_list_reads_as_its_macro() {
    for ty in [
        "Product![Coin, u8]",
        "Sum![Coin, u8]",
        "Struct! { coin: Coin, size: u8 }",
        "Struct!(Coin, u8)",
        "Enum! { Unit, Paid(Coin) }",
        "Product![Product![u8], Sum![Coin]]",
        "(Product![Coin], u8)",
        "(Product![Coin],)",
        "()",
    ] {
        check_rendered(&format!("Subject = {ty}"), ty);
    }
}

// Property: an empty list reads as its macro at any depth, and another list inside a type keeps the
//   compiler's form.
#[test]
fn a_list_inside_a_type_keeps_the_compilers_form() {
    check_rendered("Subject = Product![]", "Product![]");
    check_rendered(
        "Subject = Vec<Option<Product![]>>",
        "Vec<Option<Product![]>>",
    );
    check_rendered("Subject = Vec<Sum![]>", "Vec<Sum![]>");
    check_rendered("Subject = Vec<Product![Coin]>", "Vec<Cons<Coin, Nil>>");
}

// Property: any other type prints as the compiler prints it.
#[test]
fn another_type_prints_as_the_compiler_prints_it() {
    check_rendered("Subject<T> = Vec<(T, Coin)>", "Vec<(T, Coin)>");
    check_rendered("Subject = [Coin; 2]", "[Coin; 2]");
}

// Concern: a call can leave a type open, which the driver carries as a placeholder. The compiler
//   prints one as `!0`.
// Handled: it reads as `_`, also as an element of a tuple or a list.
#[test]
fn an_open_type_reads_as_an_underscore() {
    with_subject("", "Subject = Product![u8]", |cx, list, _| {
        let bound = ty::BoundVar::from_u32(0);
        let open = ty::PlaceholderType::new_anon(ty::UniverseIndex::ROOT, bound);
        let open = Ty::new_placeholder(cx.tcx, open);
        assert_eq!(cx.render_ty(open), "_");
        let pair = Ty::new_tup(cx.tcx, &[open, list]);
        assert_eq!(cx.render_ty(pair), "(_, Product![u8])");
    });
}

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
