//! `CanReadDelegate` on the compiler's context, over the entries of a program.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_facts::{CanListWiringEntries as _, CanReadDelegate as _};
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
