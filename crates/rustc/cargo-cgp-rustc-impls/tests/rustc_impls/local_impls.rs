//! `CanListLocalImpls` on the compiler's context.

use cargo_cgp_facts::{CanListLocalImpls as _, CanNameType as _};
use cargo_cgp_rustc_handle::byte_range;
use cargo_cgp_rustc_impls::local_trait_impls;

use crate::rustc_impls::support::with_subject;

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
