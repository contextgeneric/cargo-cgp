//! The questions on an overlap with a dispatched trait, answered by the compiler's context.
//!
//! The harness compiles each source, so no two impls conflict here.

use cargo_cgp_dispatch_overlaps::{
    CanRecognizeAutoDispatchImpl as _, CanRecognizeBuiltInType as _,
};
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_rustc_testing::trait_named;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_dispatch_overlaps::support::with_items;

/// Check which impls of the trait `trait_name` in `items` `#[cgp_auto_dispatch]` wrote, each with
/// the type that it is for, in the order of the program.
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
                (self_ty, cx.is_auto_dispatch_impl(impl_did))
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
    impl Marked for Own<u8> {}";

// Property: the blanket impl that the macro writes is told from each impl of the program, for a
//   trait without a method too, and one of the program whose bound names the hidden walk is none of
//   the macro's. A blanket impl of the program over the same types is none either.
// Relies on: the recognition of the macro, which the tests of `cargo-cgp-rustc-macro-impls` hold.
#[test]
fn the_impl_of_the_macro_is_told_from_the_programs() {
    let areas = [("__Variants__", true), ("Circle", false), ("Own<T>", false)];
    check(AREAS, "HasArea", &areas);
    check(
        AREAS,
        "Marked",
        &[("__Variants__", true), ("Own<u8>", false)],
    );
    check(AREAS, "HasSize", &[("T", false)]);
}

// Property: a type is built in exactly when no crate defines it, whatever it holds. A struct, an
//   enum, a union, a type parameter, and an associated type are not, also one that stands for a
//   number.
#[test]
fn a_built_in_type_is_told_from_the_others() {
    let items = "
        pub struct Own;
        pub union Bits { pub byte: u8 }
        pub trait Named { type Name; }
        impl Named for Own { type Name = f64; }
        pub trait Go {}
        impl<T> Go for (T, f64, bool, char, (), (T, Own), [Own; 2], &'static str, *const u8,
            fn(T) -> Own, Box<dyn Named<Name = u8>>, Own, Option<f64>, Bits, <Own as Named>::Name) {}";
    with_items(items, |cx, _| {
        let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, "Go"));
        let impl_did = impls.next().expect("the trait has an impl");
        let listed = cx.tcx.type_of(impl_did).skip_binder().tuple_fields();
        let built_in: Vec<bool> = listed.iter().map(|ty| cx.is_built_in_type(ty)).collect();
        let expected = [false, true, true, true, true, true, true, true, true, true];
        assert_eq!(built_in[..10], expected);
        assert_eq!(built_in[10..], [false; 5]);
    });
}
