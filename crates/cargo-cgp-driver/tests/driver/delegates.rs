//! The questions on what an entry maps a key to, answered by the compiler's context.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_facts::{
    CanListWiringEntries as _, CanReadDelegate as _, CanReadJoinedDelegate as _,
};
use rustc_middle::ty;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_span::def_id::DefId;

use crate::driver::subject::{trait_named, with_subject};

/// A table with an entry, a namespace with one, and a table that joins the namespace.
const SHOP: &str = "#[cgp_component(Greeter)]\n\
                    pub trait CanGreet { fn greet(&self); }\n\
                    pub struct Any<T>(pub T);\n\
                    pub struct App;\n\
                    delegate_components! { App { GreeterComponent: Any<u8> } }\n\
                    cgp_namespace! { new ShopNs { GreeterComponent: Any<String> } }\n\
                    pub struct Joined;\n\
                    delegate_components! { Joined { namespace ShopNs; } }";

/// What the entry of `impl_did` maps its key to, by the names of its types.
fn delegate(cx: RustcCx<'_, '_>, impl_did: DefId) -> Option<String> {
    let delegate = cx.delegate_of(impl_did);
    delegate.map(|ty| with_forced_trimmed_paths!(ty.to_string()))
}

// Property: an entry of a table and one of a namespace each give the type that they write.
#[test]
fn an_entry_maps_its_key_to_the_type_it_writes() {
    with_subject(SHOP, "Subject = App", |cx, app, _| {
        let [entry] = &cx.wiring_entries(app)[..] else {
            panic!("`App` has one entry");
        };
        assert_eq!(delegate(cx, entry.impl_did).as_deref(), Some("Any<u8>"));
        let namespace = trait_named(cx.tcx, "ShopNs");
        let entries: Vec<_> = cx.tcx.all_impls(namespace).collect();
        let [entry] = entries[..] else {
            panic!("`ShopNs` has one entry");
        };
        assert_eq!(delegate(cx, entry).as_deref(), Some("Any<String>"));
    });
}

// Property: the entry of a join, which is one for every key, names a parameter of its impl.
#[test]
fn a_join_maps_every_key_to_a_parameter() {
    with_subject(SHOP, "Subject = Joined", |cx, joined, _| {
        let entries = cx.wiring_entries(joined);
        let join = entries.first().expect("the join is an entry");
        let delegate = cx.delegate_of(join.impl_did).expect("the delegate");
        assert!(matches!(delegate.kind(), ty::Param(_)), "`{delegate}`");
    });
}

/// Check what the join of `Joined` with a namespace maps the type of `key` to.
fn check_joined(key: &str, expected: Option<&str>) {
    let items = "#[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 #[cgp_component(Pricer)]\n\
                 pub trait CanPrice { fn price(&self); }\n\
                 #[cgp_component(Mover)]\n\
                 #[prefix(@app in BaseNs)]\n\
                 pub trait CanMove { fn go(&self); }\n\
                 pub struct Any<T>(pub T);\n\
                 cgp_namespace! { new BaseNs { GreeterComponent: Any<u8> } }\n\
                 cgp_namespace! { new ShopNs: BaseNs { String: Any<String> } }\n\
                 pub struct Joined;\n\
                 delegate_components! { Joined { namespace ShopNs; } }";
    with_subject(items, &format!("Subject{key}"), |cx, key_ty, _| {
        let joined = cx
            .tcx
            .hir_crate_items(())
            .definitions()
            .map(|local| local.to_def_id())
            .find(|&did| {
                cx.tcx
                    .opt_item_name(did)
                    .is_some_and(|name| name.as_str() == "Joined")
            })
            .expect("the source declares `Joined`");
        let table = cx
            .tcx
            .type_of(joined)
            .instantiate_identity()
            .skip_norm_wip();
        let entries = cx.wiring_entries(table);
        let join = entries.first().expect("the join is an entry");
        let delegate = cx.joined_delegate(join.impl_did, join.key, key_ty);
        let shown = delegate.map(|ty| with_forced_trimmed_paths!(ty.to_string()));
        assert_eq!(shown.as_deref(), expected, "the key `{key}`");
    });
}

// Property: a join maps a key to what the namespace, or a parent of it, has for the key, a redirect
//   included, and a key that neither has to nothing.
#[test]
fn a_join_maps_one_key_as_its_namespace_does() {
    check_joined(" = String", Some("Any<String>"));
    check_joined(" = GreeterComponent", Some("Any<u8>"));
    check_joined(
        " = MoverComponent",
        Some(
            "RedirectLookup<Joined, PathCons<Symbol<3, Chars<'a', Chars<'p', Chars<'p', Nil>>>>, PathCons<MoverComponent, Nil>>>",
        ),
    );
    check_joined(" = PricerComponent", None);
    check_joined("<T> = Vec<T>", None);
}

// Property: an impl that is no entry has none.
#[test]
fn an_impl_of_another_trait_maps_nothing() {
    let items = "pub struct App;\n\
                 impl Iterator for App {\n\
                 type Item = u8;\n\
                 fn next(&mut self) -> Option<u8> { None }\n\
                 }";
    with_subject(items, "Subject = App", |cx, _, _| {
        let iterator = trait_named(cx.tcx, "Iterator");
        let own = cx.tcx.all_impls(iterator).find(|did| did.is_local());
        assert_eq!(delegate(cx, own.expect("the impl")), None);
    });
}
