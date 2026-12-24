//! `CanDecodeSymbol` on the compiler's context, over types that the compiler built.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_driver::resolve::cache::ResolveCache;
use cargo_cgp_facts::CanDecodeSymbol as _;
use cargo_cgp_rustc_testing::with_tcx;
use rustc_hir::def::DefKind;

/// Check that the compiler's context decodes `ty`, a type as a source writes it, to `expected`.
///
/// `items` are the source's other items.
fn check_decoded(items: &str, ty: &str, expected: Option<&str>) {
    check_alias(items, &format!("Subject = {ty}"), expected);
}

/// Check that the compiler's context decodes the type of `alias` to `expected`, where `alias` is
/// the rest of a `pub type` item that is named `Subject`.
fn check_alias(items: &str, alias: &str, expected: Option<&str>) {
    let source = format!("use cgp::prelude::*;\n{items}\npub type {alias};\n");
    with_tcx(&source, |tcx| {
        let subject = tcx
            .hir_free_items()
            .map(|item| item.owner_id.to_def_id())
            .find(|&item| {
                tcx.def_kind(item) == DefKind::TyAlias && tcx.item_name(item).as_str() == "Subject"
            })
            .expect("the source declares the alias `Subject`");
        let ty = tcx.type_of(subject).instantiate_identity().skip_norm_wip();
        let cache = ResolveCache::default();
        let cx = RustcCx { tcx, cache: &cache };
        assert_eq!(
            cx.decode_symbol(ty).as_deref(),
            expected,
            "decoding `{alias}`"
        );
    });
}

// Property: the property of `CanDecodeSymbol`, on a name, on the empty string, and on a string that
// has more bytes than characters.
#[test]
fn a_symbol_decodes_to_its_string() {
    for string in ["height", "", "größe"] {
        check_decoded("", &format!("Symbol!({string:?})"), Some(string));
    }
}

// Property: a type of another kind, CGP's other field tag included, spells no string.
#[test]
fn a_type_that_is_no_symbol_does_not_decode() {
    let items = "use cgp::core::field::types::Index;";
    for ty in ["u8", "Index<0>", "Product![u8]"] {
        check_decoded(items, ty, None);
    }
}

// Concern: a program can write the types behind `Symbol!` by hand, with another length than its
// characters have, or without an end, and the macro would write neither.
// Handled: the length is compared with the decoded string's, and the characters must end in `Nil`.
#[test]
fn a_symbol_that_the_macro_does_not_write_does_not_decode() {
    let items = "use cgp::core::field::types::{Chars, Nil, Symbol};";
    check_decoded(items, "Symbol<1, Chars<'a', Nil>>", Some("a"));
    check_decoded(items, "Symbol<2, Chars<'a', Nil>>", None);
    check_decoded(items, "Symbol<1, Chars<'a', u8>>", None);
    check_decoded(items, "Symbol<1, Chars<'a', String>>", None);
}

// Concern: a generic impl names a symbol whose characters are not known yet.
// Handled: a character or a length that is a parameter has no value to read.
#[test]
fn a_symbol_with_a_parameter_does_not_decode() {
    let items = "use cgp::core::field::types::{Chars, Nil, Symbol};";
    let character = "Subject<const CHAR: char> = Symbol<1, Chars<CHAR, Nil>>";
    check_alias(items, character, None);
    let length = "Subject<const LEN: usize> = Symbol<LEN, Chars<'a', Nil>>";
    check_alias(items, length, None);
}

// Concern: a program can have a `Symbol` of its own with the same parameters.
// Handled: each type is matched by its crate too.
#[test]
fn a_symbol_of_another_crate_does_not_decode() {
    let items = "use cgp::core::field::types::{Chars, Nil};\n\
                 pub struct Symbol<const LEN: usize, Chars>(pub Chars);";
    check_decoded(items, "Symbol<1, Chars<'a', Nil>>", None);
}
