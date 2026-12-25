//! `CanFindImportPath` on the compiler's context, over the items of a program and of its crates.

use cargo_cgp_facts::CanFindImportPath as _;

use crate::rustc_import_paths::support::with_subject;

/// Check the path that the compiler's context finds for the struct `ty`.
fn check_import(ty: &str, expected: Option<&str>) {
    let items =
        "pub mod shop { mod back { pub struct Coin; } pub use back::Coin; pub struct Bag; }";
    with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
        let item = subject.ty_adt_def().expect("the type is a struct").did();
        assert_eq!(
            cx.import_path(item).as_deref(),
            expected,
            "importing `{ty}`"
        );
    });
}

// Property: an item of this crate has the path of its declaration, a private module on it included.
#[test]
fn a_local_item_has_the_path_of_its_declaration() {
    check_import("shop::Bag", Some("crate::shop::Bag"));
    check_import("shop::Coin", Some("crate::shop::back::Coin"));
}

// Property: an item of another crate has its shortest public path from a direct dependency, not the
//   path in the crate that defines it.
#[test]
fn a_foreign_item_has_its_shortest_public_path() {
    check_import(
        "cgp::core::error::ErrorTypeProviderComponent",
        Some("cgp::core::error::ErrorTypeProviderComponent"),
    );
    check_import("UseType<u8>", Some("cgp::prelude::UseType"));
    check_import("Vec<u8>", Some("std::vec::Vec"));
}
