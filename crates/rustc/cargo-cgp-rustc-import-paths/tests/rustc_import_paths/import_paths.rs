//! The path that imports an item, and whether the item has another, over the items of a program and
//! of its crates.

use cargo_cgp_facts::CanFindImportPath as _;
use cargo_cgp_rustc_components::key_modules;
use cargo_cgp_rustc_import_paths::{has_one_import_path, hiding_crate};
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::{CRATE_DEF_ID, DefId, LocalDefId};

use crate::rustc_import_paths::support::with_subject;

/// Check the path that the compiler's context finds for the struct `ty`, at the crate's root.
fn check_import(ty: &str, expected: Option<&str>) {
    with_subject("", &format!("Subject = {ty}"), |cx, subject, _| {
        let item = subject.ty_adt_def().expect("the type is a struct").did();
        assert_eq!(
            cx.import_path(item, None).as_deref(),
            expected,
            "importing `{ty}`"
        );
    });
}

/// The definition of the program that is named `name`.
fn definition(tcx: TyCtxt<'_>, name: &str) -> DefId {
    let is_named = |def: &LocalDefId| {
        let found = tcx.opt_item_name(def.to_def_id());
        found.is_some_and(|found| found.as_str() == name)
    };
    let found = tcx.hir_crate_items(()).definitions().find(is_named);
    found.expect("the program defines the name").to_def_id()
}

// Property: an item of this crate has the path of its declaration where the module that needs it
//   can see each part of that path, and none elsewhere. The body of a function is on no path.
// Concern: a re-export of `Coin` that the root can see could pass for a path of its declaration.
// Handled: the declaration alone is asked, so the item has no path there.
#[test]
fn a_local_item_has_the_path_of_its_declaration_where_it_is_visible() {
    let items = "pub mod shop {
            mod back { pub struct Coin; struct Hidden; }
            pub use back::Coin;
            pub struct Bag;
            struct Till;
            pub mod desk { pub struct Clerk; }
        }
        pub fn body() { pub struct Token; }";
    for (item, owner, expected) in [
        ("Bag", None, Some("crate::shop::Bag")),
        ("Coin", None, None),
        ("Till", None, None),
        ("Coin", Some("Clerk"), Some("crate::shop::back::Coin")),
        ("Till", Some("Clerk"), Some("crate::shop::Till")),
        ("Hidden", Some("Clerk"), None),
        ("Token", None, None),
    ] {
        with_subject(items, "Subject = ()", |cx, _, _| {
            let owner_did = owner.map(|owner| definition(cx.tcx, owner));
            let found = cx.import_path(definition(cx.tcx, item), owner_did);
            assert_eq!(found.as_deref(), expected, "`{item}` for {owner:?}");
        });
    }
}

/// The short name of the key `key`, which has one.
fn short_name_of(tcx: TyCtxt<'_>, key: DefId) -> DefId {
    key_modules(tcx, key)
        .expect("the key has its modules")
        .short_name
}

// Property: a key of an abstract type has the path beside its trait, and its short name the path
//   through the public module there. A module has both paths where it sees the module of the trait,
//   and neither elsewhere.
// Inputs: a trait at the root, in a public module, and in a private one, each for the root and for
//   the trait's own module.
// Concern: the trait's own module sees the private module that declares the two.
// Handled: the path goes through the exports there too.
#[test]
fn a_key_and_its_short_name_have_their_paths_beside_the_trait() {
    let items = "#[cgp_type] pub trait HasRootType { type Root; }
        pub mod types {
            use cgp::prelude::*;
            #[cgp_type] pub trait HasScalarType { type Scalar; }
            pub struct Clerk;
            mod back {
                use cgp::prelude::*;
                #[cgp_type] pub trait HasUnitType { type Unit; }
                pub struct Guard;
            }
        }";
    with_subject(items, "Subject = ()", |cx, _, _| {
        for (key, short_name, user, trait_module) in [
            (
                "RootTypeProviderComponent",
                "root_type_provider::Root",
                None,
                Some("crate"),
            ),
            (
                "ScalarTypeProviderComponent",
                "scalar_type_provider::Scalar",
                None,
                Some("crate::types"),
            ),
            (
                "ScalarTypeProviderComponent",
                "scalar_type_provider::Scalar",
                Some("Clerk"),
                Some("crate::types"),
            ),
            (
                "UnitTypeProviderComponent",
                "unit_type_provider::Unit",
                None,
                None,
            ),
            (
                "UnitTypeProviderComponent",
                "unit_type_provider::Unit",
                Some("Guard"),
                Some("crate::types::back"),
            ),
        ] {
            let key_did = definition(cx.tcx, key);
            let owner = user.map(|user| definition(cx.tcx, user));
            for (item, name) in [(key_did, key), (short_name_of(cx.tcx, key_did), short_name)] {
                let expected = trait_module.map(|module| format!("{module}::{name}"));
                assert_eq!(
                    cx.import_path(item, owner),
                    expected,
                    "`{name}` for {user:?}"
                );
            }
        }
    });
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

// Property: the private module that `#[cgp_type]` writes around a key and its short name gives no
//   second path to either, in this crate or another. A re-export elsewhere does, and so does a
//   module that the program wrote around its own struct.
// Inputs: the crate's root, which cannot see the private module, and the trait's own module, which
//   can.
#[test]
fn a_key_and_its_short_name_have_one_path_beside_the_trait() {
    let types = "pub mod types {
            use cgp::prelude::*;
            #[cgp_type] pub trait HasScalarType { type Scalar; }
            pub struct Clerk;
        }";
    for (facade, expected) in [
        ("", true),
        ("pub mod facade { pub use crate::types::*; }", false),
    ] {
        with_subject(&format!("{types} {facade}"), "Subject = ()", |cx, _, _| {
            let key = definition(cx.tcx, "ScalarTypeProviderComponent");
            let short_name = short_name_of(cx.tcx, key);
            let clerk = definition(cx.tcx, "Clerk").expect_local();
            let own = cx.tcx.parent_module_from_def_id(clerk).to_local_def_id();
            for from in [CRATE_DEF_ID, own] {
                for item in [key, short_name] {
                    let found = has_one_import_path(cx.tcx, item, from);
                    assert_eq!(found, expected, "{item:?} from {from:?} with `{facade}`");
                }
            }
        });
    }
    with_subject(
        "",
        "Subject = cgp::core::error::ErrorTypeProviderComponent",
        |cx, subject, _| {
            let key = subject.ty_adt_def().expect("the key is a struct").did();
            for item in [key, short_name_of(cx.tcx, key)] {
                let found = has_one_import_path(cx.tcx, item, CRATE_DEF_ID);
                assert!(found, "{item:?} of `cgp`");
            }
        },
    );
    check_one_path(
        "pub mod own { pub struct Key; pub type Coin = Key; } pub use own::Key;",
        "own::Key",
        false,
    );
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
