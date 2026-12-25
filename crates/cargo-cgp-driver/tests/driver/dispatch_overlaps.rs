//! The questions on an overlap with a dispatched trait, answered by the compiler's context.
//!
//! The harness compiles each source, so no two impls conflict here.

use cargo_cgp_dispatch_overlaps::CanRecognizeWalkBound as _;
use cargo_cgp_driver::resolve::query::local_trait_impls;
use cargo_cgp_facts::{CanListLocalImpls as _, CanNameType as _};
use cargo_cgp_rustc_handle::byte_range;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::driver::undeclared_traits::with_items;

/// Check which impls of the trait `trait_name` in `items` have a bound on a walk, each with the
/// type that it is for, in the order of the program.
fn check(items: &str, trait_name: &str, expected: &[(&str, bool)]) {
    with_items(items, |cx, _| {
        let found: Vec<(String, bool)> = local_trait_impls(cx.tcx)
            .map(|local| {
                (
                    cx.tcx.impl_trait_ref(local).skip_binder(),
                    local.to_def_id(),
                )
            })
            .filter(|(of, _)| cx.tcx.item_name(of.def_id).as_str() == trait_name)
            .map(|(of, impl_did)| {
                let self_ty = with_forced_trimmed_paths!(of.self_ty().to_string());
                (self_ty, cx.has_walk_bound(impl_did))
            })
            .collect();
        let expected = expected.iter().map(|&(ty, has)| (ty.to_owned(), has));
        assert_eq!(found, expected.collect::<Vec<_>>(), "`{trait_name}`");
    });
}

/// Traits that `#[cgp_auto_dispatch]` implements, and one that the program implements itself.
const AREAS: &str = "
    use cgp::core::field::traits::HasFields;
    pub struct Circle;
    #[cgp_auto_dispatch]
    pub trait HasArea { fn area(&self) -> f64; fn scale(&mut self, by: f64); }
    impl HasArea for Circle {
        fn area(&self) -> f64 { 3.0 }
        fn scale(&mut self, _by: f64) {}
    }
    #[cgp_auto_dispatch]
    pub trait Marked {}
    pub trait HasSize { fn size(&self) -> f64; }
    impl<T: HasFields + HasArea> HasSize for T { fn size(&self) -> f64 { self.area() } }
    pub struct Own<T>(pub T);
    impl<T> HasArea for Own<T>
    where
        for<'a> T: __CgpDispatchWalk__HasArea__area<'a, u8>,
    {
        fn area(&self) -> f64 { 0.0 }
        fn scale(&mut self, _by: f64) {}
    }
    pub trait __CgpDispatchWalk__Fake__area {}
    impl<T: __CgpDispatchWalk__Fake__area> Marked for Own<T> {}";

// Property: the blanket impl that the macro writes has a bound on a walk when the trait has a
//   method, and an impl of the program has one only when it names the walk of such a trait.
// Concern: a trait that only takes the name of a walk could make the program's impl the macro's.
// Handled: a walk is known by its impls, as `dispatch_walks.rs` tests.
#[test]
fn a_walk_tells_the_impl_of_the_macro() {
    let areas = [("__Variants__", true), ("Circle", false), ("Own<T>", true)];
    check(AREAS, "HasArea", &areas);
    check(
        AREAS,
        "Marked",
        &[("__Variants__", false), ("Own<T>", false)],
    );
    check(AREAS, "HasSize", &[("T", false)]);
}

// Property: the step of a walk has a bound on the walk that goes on, and its end has none. The
//   impls that `#[derive_dispatch]` writes for `UseDispatch` have one, and those of the component's
//   other providers have none.
#[test]
fn the_other_impls_with_a_walk_are_those_of_the_macros() {
    let step = [
        ("Either<Field<__Tag__, __Value__>, __Rest__>", true),
        ("Void", false),
    ];
    check(AREAS, "__CgpDispatchWalk__HasArea__area", &step);
    let encoder = "#[cgp_component(Encoder)]\n\
                   #[derive_dispatch]\n\
                   pub trait CanEncode<T> { fn encode(&self, #[dispatch] value: &T) -> String; }";
    let providers = [
        ("__Provider__", false),
        ("UseContext", false),
        ("RedirectLookup<__Components__, __Path__>", false),
        ("UseDispatch<__Inner__>", true),
    ];
    check(encoder, "Encoder", &providers);
    check(encoder, "IsProviderFor", &providers[1..]);
    let calculator = "#[cgp_component(AreaCalculator)]\n\
                      #[derive_dispatch]\n\
                      pub trait CanCalculateArea { fn area(#[dispatch] &self) -> f64; }";
    check(calculator, "AreaCalculator", &providers);
    check(calculator, "IsProviderFor", &providers[1..]);
}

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
    with_items(items, |cx, _| {
        let names: Vec<Option<String>> = local_trait_impls(cx.tcx)
            .map(|local| byte_range(cx.tcx.def_span(local)))
            .flat_map(|range| cx.local_impls_at(range))
            .filter(|found| cx.tcx.item_name(found.trait_did).as_str() == "HasArea")
            .map(|found| cx.type_name(found.self_ty))
            .collect();
        assert_eq!(names, [None, Some("Tile".to_owned())]);
    });
}
