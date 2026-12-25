//! The questions on two conflicting impls, answered by the compiler's context.
//!
//! The harness compiles each source, so no two impls of one conflict here. The tests ask about
//! impls that share a place, and about keys of different tables.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_driver::resolve::query::byte_range;
use cargo_cgp_facts::{
    CanDescribeKeyByOwnName as _, CanListLocalImpls as _, CanListWiringEntries as _,
};
use cargo_cgp_wiring_conflicts::{
    CanCompareKeys as _, CanDescribeNamespace as _, CanRecognizeProviderMarker as _, ConflictSide,
};
use cargo_cgp_wiring_key::WiringKey;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_span::def_id::DefId;

use crate::driver::subject::{trait_named, with_subject};

/// The traits and the types of the impls that share the place of the impl `impl_did`.
fn impls_beside(cx: RustcCx<'_, '_>, impl_did: DefId) -> Vec<String> {
    let range = byte_range(cx.tcx.def_span(impl_did));
    cx.local_impls_at(range)
        .iter()
        .map(|found| {
            let name = cx.tcx.item_name(found.trait_did);
            with_forced_trimmed_paths!(format!("{name} for {}", found.self_ty))
        })
        .collect()
}

// Property: at the place of an entry are the impls that the macro wrote for it, each with its trait
//   and its type, and none of the entry beside it. An impl of the program's own stands alone.
#[test]
fn an_entry_shares_its_place_with_its_twin() {
    let items = "#[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 #[cgp_component(Pricer)]\n\
                 pub trait CanPrice { fn price(&self); }\n\
                 pub struct Any;\n\
                 pub struct App;\n\
                 delegate_components! { App { GreeterComponent: Any, PricerComponent: Any } }\n\
                 impl Clone for App { fn clone(&self) -> Self { App } }";
    with_subject(items, "Subject = App", |cx, app, _| {
        let entries = cx.wiring_entries(app);
        assert_eq!(entries.len(), 2);
        for entry in entries {
            let mut beside = impls_beside(cx, entry.impl_did);
            beside.sort();
            assert_eq!(
                beside,
                ["DelegateComponent for App", "IsProviderFor for App"]
            );
        }
        let clone = cx.tcx.all_impls(trait_named(cx.tcx, "Clone"));
        let own = clone.into_iter().find(|did| did.is_local());
        assert_eq!(impls_beside(cx, own.expect("the impl")), ["Clone for App"]);
    });
}

// Property: of the impls that two attributes of one site give, the earlier attribute's comes first.
#[test]
fn the_impls_of_two_attributes_stand_in_written_order() {
    for (first, second) in [("OneNs", "TwoNs"), ("TwoNs", "OneNs")] {
        let items = format!(
            "cgp_namespace! {{ new OneNs {{}} }}\n\
             cgp_namespace! {{ new TwoNs {{}} }}\n\
             #[cgp_component(Greeter)]\n\
             #[prefix(@one in {first})]\n\
             #[prefix(@two in {second})]\n\
             pub trait CanGreet {{ fn greet(&self); }}"
        );
        with_subject(&items, "Subject = GreeterComponent", |cx, _, _| {
            let impls: Vec<_> = cx.tcx.all_impls(trait_named(cx.tcx, first)).collect();
            let [route] = impls[..] else {
                panic!("`{first}` has one entry");
            };
            let mut beside = impls_beside(cx, route);
            beside.retain(|found| found.contains("Ns for"));
            assert_eq!(
                beside,
                [first, second].map(|name| format!("{name} for GreeterComponent"))
            );
        });
    }
}

// Property: of the impls that one macro of the program puts at one place, the one that it writes
//   first comes first, also where each is in a module of its own.
// Concern: a decision takes the first impl at a caret, so another order would name another context.
// Handled: the impls are listed in the order of the expanded program's items.
#[test]
fn the_impls_of_one_macro_stand_in_written_order() {
    for order in ["Shop Mall", "Mall Shop"] {
        let items = format!(
            "#[cgp_component(Greeter)]\n\
             pub trait CanGreet {{ fn greet(&self); }}\n\
             #[cgp_impl(new GreetHello)]\n\
             impl Greeter {{ fn greet(&self) {{}} }}\n\
             pub struct Shop;\n\
             pub struct Mall;\n\
             macro_rules! wire_and_check {{ ($($context:ident $module:ident)*) => {{ $(\n\
                 delegate_components! {{ $context {{ GreeterComponent: GreetHello }} }}\n\
                 pub mod $module {{\n\
                     use super::*;\n\
                     check_components! {{ $context {{ GreeterComponent }} }}\n\
                 }}\n\
             )* }} }}\n\
             wire_and_check! {{ {} }}",
            order
                .replace("Shop", "Shop shop")
                .replace("Mall", "Mall mall")
        );
        with_subject(&items, "Subject = Shop", |cx, _, _| {
            let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, "__CheckShop"));
            let of_shop = impls.next().expect("the check has an impl");
            let expected: Vec<String> = order
                .split(' ')
                .map(|context| format!("__Check{context} for {context}"))
                .collect();
            assert_eq!(impls_beside(cx, of_shop), expected);
        });
    }
}

// Property: only CGP's own `IsProviderFor` is the marker, and not a trait of the program with that
//   name.
#[test]
fn a_trait_of_the_name_alone_is_no_provider_marker() {
    let items = "pub mod own { pub trait IsProviderFor {} }\n\
                 pub struct App;\n\
                 impl own::IsProviderFor for App {}\n\
                 #[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 #[cgp_impl(new GreetHello)]\n\
                 impl Greeter { fn greet(&self) {} }";
    with_subject(items, "Subject = App", |cx, _, _| {
        let named: Vec<DefId> = cx
            .tcx
            .all_traits_including_private()
            .filter(|&did| cx.tcx.item_name(did).as_str() == "IsProviderFor")
            .collect();
        assert_eq!(named.len(), 2, "CGP's trait and the program's");
        for did in named {
            assert_eq!(cx.is_provider_marker(did), !did.is_local());
        }
        assert!(!cx.is_provider_marker(trait_named(cx.tcx, "Greeter")));
    });
}

// Property: a namespace reads by its trait, with the arguments that come before the table and
//   without the table.
#[test]
fn a_namespace_reads_as_a_program_names_it() {
    let items = "cgp_namespace! { new ShopNs { String: Any } }\n\
                 #[cgp_component(Shower)]\n\
                 pub trait CanShow<Item> { fn show(&self, item: Item); }\n\
                 pub struct Any;\n\
                 #[cgp_impl(new ShowText)]\n\
                 #[default_impl(String in DefaultImpls1<ShowerComponent>)]\n\
                 impl Shower<String> { fn show(&self, _item: String) {} }";
    let items = format!("use cgp::core::component::DefaultImpls1;\n{items}");
    with_subject(&items, "Subject = Any", |cx, _, _| {
        // A test's compilation shortens no path, so the marker prints with its whole path without
        // the wrapper here.
        for (name, expected) in [
            ("ShopNs", "ShopNs"),
            ("DefaultImpls1", "DefaultImpls1<ShowerComponent>"),
        ] {
            let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, name));
            let own = impls.find(|did| did.is_local()).expect("the entry");
            assert_eq!(
                with_forced_trimmed_paths!(cx.describe_namespace(own)),
                expected
            );
        }
    });
}

/// The key that two entries share.
#[derive(Debug, PartialEq)]
enum Shared {
    /// They share none.
    Nothing,
    /// The key has no wording.
    Unworded,
    /// The key is this path.
    Path(&'static str),
}

/// Check the comparison of the keys `first` and `later`, each the key of the one entry of a table:
/// whether each covers the other, and the key that they share.
fn check_keys(first: &str, later: &str, covers: (bool, bool), expected: Shared) {
    let items = format!(
        "pub struct Any;\n\
         pub struct Eval;\n\
         pub struct Wrap<T>(pub T);\n\
         pub struct First;\n\
         pub struct Later;\n\
         delegate_components! {{ First {{ {first}: Any }} }}\n\
         delegate_components! {{ Later {{ {later}: Any }} }}"
    );
    with_subject(&items, "Subject = (First, Later)", |cx, tables, _| {
        let [first_side, later_side] = [0, 1].map(|place| {
            let entries = cx.wiring_entries(tables.tuple_fields()[place]);
            let [entry] = &entries[..] else {
                panic!("each table has one entry");
            };
            ConflictSide::<RustcCx<'_, '_>> {
                impl_did: entry.impl_did,
                key: entry.key,
            }
        });
        assert_eq!(
            (
                cx.covers_key(&first_side, &later_side),
                cx.covers_key(&later_side, &first_side),
            ),
            covers,
            "`{first}` and `{later}`: which covers the other"
        );
        let shared = cx.shared_key(&first_side, &later_side);
        let worded = shared.and_then(|key| cx.describe_key_by_own_name(key, later_side.impl_did));
        let (shares, path) = match expected {
            Shared::Nothing => (false, None),
            Shared::Unworded => (true, None),
            Shared::Path(path) => (true, Some(WiringKey::Path(path.to_owned()))),
        };
        assert_eq!(shared.is_some(), shares, "`{first}` and `{later}`: a key");
        assert_eq!(worded, path, "`{first}` and `{later}`: the key's wording");
    });
}

// Property: a key covers another exactly when it matches every key that the other does, and the key
//   that two share is the most general one that both match.
#[test]
fn two_keys_compare_by_what_they_match() {
    // One covers the other, in either order. The shared key is then the narrower one.
    let (wide, narrow) = ("@app.<T> Wrap<T>", "@app.Wrap<u64>");
    check_keys(wide, narrow, (true, false), Shared::Path("@app.Wrap<u64>"));
    check_keys(narrow, wide, (false, true), Shared::Path("@app.Wrap<u64>"));
    // A path covers the longer paths beneath it.
    check_keys(
        "@app",
        "@app.Eval",
        (true, false),
        Shared::Path("@app.Eval"),
    );
    // Neither covers the other, and they share a part.
    check_keys(
        "@app.Eval",
        "@app.<Code> Code.u64",
        (false, false),
        Shared::Path("@app.Eval.u64"),
    );
    // Each covers the other: they are one key, with names of its own in each entry.
    check_keys(
        "@app.<A> A.u8",
        "@app.<B> B.u8",
        (true, true),
        Shared::Path("@app.B.u8"),
    );
    // They share nothing.
    check_keys("@app.Eval", "@app.u64", (false, false), Shared::Nothing);
}

// Property: the shared key names a parameter as the later entry does, and a part that only the
//   earlier entry leaves open reads as `_`. Where that part is the end of the earlier path, which
//   is the longer one, the key has no wording.
#[test]
fn a_shared_key_is_written_as_the_later_entry_writes_it() {
    check_keys(
        "@app.<Code> Code.u64",
        "@app.Eval",
        (false, false),
        Shared::Unworded,
    );
    check_keys(
        "@app.<A> A.u8",
        "@app.<B> B",
        (false, true),
        Shared::Unworded,
    );
    check_keys(
        "@app.<T> Wrap<T>",
        "@app.<Item> Item",
        (false, true),
        Shared::Path("@app.Wrap<_>"),
    );
}
