//! The path that imports an item, and whether the item has another, over the items of a program and
//! of its crates.

use cargo_cgp_facts::CanFindImportPath as _;
use cargo_cgp_rustc_import_paths::{has_one_import_path, hiding_crate};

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

/// Check whether `Coin` or, in its place, the struct that `alias` stands for has one path into the
/// module of the alias, in a program that also has `items`.
fn check_one_path(items: &str, alias: &str, expected: bool) {
    let items = format!("pub mod shop {{ pub struct Coin; }}\n{items}");
    with_subject(
        &items,
        &format!("Subject = {alias}"),
        |cx, subject, alias_did| {
            let item = subject.ty_adt_def().expect("the type is a struct").did();
            let module = cx.tcx.parent_module_from_def_id(alias_did.expect_local());
            let found = has_one_import_path(cx.tcx, item, module.to_local_def_id());
            assert_eq!(found, expected, "`{alias}` with `{items}`");
        },
    );
}

// Property: a second path to an item counts only where the module can see it. An item of another
//   crate that the crate re-exports in several modules has several.
#[test]
fn an_item_has_one_import_path_or_more() {
    check_one_path("", "shop::Coin", true);
    check_one_path(
        "pub mod facade { pub use crate::shop::Coin; }",
        "shop::Coin",
        false,
    );
    check_one_path(
        "pub mod facade { use crate::shop::Coin; }",
        "shop::Coin",
        true,
    );
    check_one_path("", "UseType<u8>", false);
}

// Property: only an item of another crate that no public path of that crate holds is hidden by it.
//   One that is exported under any path is not, and neither is one of this crate, private or not.
#[test]
fn a_crate_hides_the_items_that_it_exports_by_no_path() {
    let items = "mod back { pub struct Coin; }";
    for (ty, expected) in [
        ("back::Coin", None),
        ("Vec<u8>", None),
        ("cgp::core::error::ErrorTypeProviderComponent", None),
        ("std::iter::Map<std::vec::IntoIter<u8>, fn(u8)>", None),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            let item = subject.ty_adt_def().expect("the type is a struct").did();
            let hidden = hiding_crate(cx.tcx, item);
            assert_eq!(hidden.as_ref().map(|by| by.as_str()), expected, "`{ty}`");
        });
    }
    // A `Vec` holds a `RawVec`, whose module is private in `alloc`.
    with_subject("", "Subject = Vec<u8>", |cx, subject, _| {
        let vec = subject.ty_adt_def().expect("the type is a struct");
        let buffer = vec.all_fields().next().expect("the struct has a field");
        let raw_vec = cx.tcx.type_of(buffer.did).skip_binder();
        let item = raw_vec.ty_adt_def().expect("the field is a struct").did();
        assert_eq!(cx.tcx.item_name(item).as_str(), "RawVec");
        let hidden = hiding_crate(cx.tcx, item).expect("no path exports it");
        assert_eq!(hidden.as_str(), "alloc");
    });
}
