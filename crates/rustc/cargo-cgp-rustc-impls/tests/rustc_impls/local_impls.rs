//! `CanListLocalImpls` on the compiler's context.

use cargo_cgp_facts::{CanListLocalImpls as _, CanNameType as _};
use cargo_cgp_rustc_handle::byte_range;
use cargo_cgp_rustc_impls::local_trait_impls;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_span::def_id::DefId;

use crate::rustc_impls::support::{ReaderCx, trait_named, with_subject};

// Property: an impl has the type as the program writes it, so an associated type has no name even
//   when it stands for an enum, while an alias reads as its type.
#[test]
fn an_impl_for_an_associated_type_has_a_type_without_a_name() {
    let items = "
        pub enum Shape { Round }
        pub enum Tile { Flat }
        pub trait HasShapeType { type Shape; }
        pub struct App;
        impl HasShapeType for App { type Shape = Shape; }
        pub type Slab = Tile;
        pub trait HasArea {}
        impl HasArea for <App as HasShapeType>::Shape {}
        impl HasArea for Slab {}";
    with_subject(items, "Subject = u8", |cx, _, _| {
        let names: Vec<Option<String>> = local_trait_impls(cx.tcx)
            .map(|local| byte_range(cx.tcx.def_span(local)))
            .flat_map(|range| cx.local_impls_at(range))
            .filter(|found| cx.tcx.item_name(found.trait_did).as_str() == "HasArea")
            .map(|found| cx.type_name(found.self_ty))
            .collect();
        assert_eq!(names, [None, Some("Tile".to_owned())]);
    });
}

/// The traits and the types of the impls that share the place of the impl `impl_did`.
fn impls_beside(cx: ReaderCx<'_>, impl_did: DefId) -> Vec<String> {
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
    with_subject(items, "Subject = App", |cx, _, _| {
        let of_table = cx.tcx.all_impls(trait_named(cx.tcx, "DelegateComponent"));
        let entries: Vec<_> = of_table.filter(|did| did.is_local()).collect();
        assert_eq!(entries.len(), 2);
        for entry in entries {
            let mut beside = impls_beside(cx, entry);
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
