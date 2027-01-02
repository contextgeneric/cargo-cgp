//! The impls of a check, found by the place of an entry.

use cargo_cgp_rustc_check_impls::{
    CheckImpl, can_use_component_supertrait, check_impls_at, impl_self_ty_span,
    provider_check_supertrait,
};
use cargo_cgp_rustc_testing::{trait_named, with_tcx};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// A table that checks two components, one that checks a provider, and a check by hand.
const SHOP: &str = "
    use cgp::core::component::CanUseComponent;
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_component(Waver)]
    pub trait CanWave { fn wave(&self); }
    #[cgp_impl(new Hello)]
    impl Greeter { fn greet(&self) {} }
    #[cgp_impl(Hello)]
    impl Waver { fn wave(&self) {} }
    pub struct App;
    delegate_components! { App { [GreeterComponent, WaverComponent]: Hello } }
    check_components! { App { GreeterComponent, WaverComponent } }
    check_components! {
        #[check_trait(CheckHello)]
        #[check_providers(Hello)]
        App { GreeterComponent }
    }
    pub trait ByHand: CanUseComponent<GreeterComponent> {}
    impl ByHand for App {}
    pub trait Above: ByHand {}
";

/// The impls of the trait `name`, in the compiler's order.
fn impls_of(tcx: TyCtxt<'_>, name: &str) -> Vec<DefId> {
    tcx.all_impls(trait_named(tcx, name)).collect()
}

/// The checks of a context at `span`.
fn checks_at(tcx: TyCtxt<'_>, span: Span) -> Vec<CheckImpl<'_>> {
    check_impls_at(tcx, span, can_use_component_supertrait).collect()
}

// Property: at the place of an entry is its own impl alone, with the context and the component that
//   the entry is about. A check that a program writes by hand is found the same way.
#[test]
fn a_check_is_found_by_the_place_of_its_entry() {
    with_tcx(SHOP, |tcx| {
        let mut entries = impls_of(tcx, "__CheckApp");
        assert_eq!(entries.len(), 2, "one impl for each entry");
        entries.extend(impls_of(tcx, "ByHand"));
        let components = ["GreeterComponent", "WaverComponent", "GreeterComponent"];
        for (impl_did, component) in std::iter::zip(entries, components) {
            let span = impl_self_ty_span(tcx, impl_did).expect("an impl of the program");
            let [check] = checks_at(tcx, span)[..] else {
                panic!("one check is at the entry");
            };
            assert_eq!(check.impl_did, impl_did);
            assert_eq!(check.trait_did, tcx.impl_trait_id(impl_did));
            let asserted = check.asserted.as_trait_clause().expect("a trait clause");
            let args = asserted.skip_binder().trait_ref.args;
            let named = args.types().take(2).map(|ty| {
                let def = ty.ty_adt_def().expect("a struct");
                tcx.item_name(def.did()).to_string()
            });
            assert_eq!(named.collect::<Vec<_>>(), ["App", component]);
        }
    });
}

// Property: the place has to be the entry's exactly, and the trait one with the supertrait that the
//   caller looks for. That of the trait's own declaration counts alone.
#[test]
fn another_place_or_trait_has_no_check() {
    with_tcx(SHOP, |tcx| {
        let entry = impls_of(tcx, "__CheckApp")[0];
        assert!(checks_at(tcx, tcx.def_span(entry)).is_empty());
        let of_provider = impl_self_ty_span(tcx, impls_of(tcx, "CheckHello")[0]);
        assert!(checks_at(tcx, of_provider.expect("a place")).is_empty());
        for (name, is_check) in [
            ("__CheckApp", true),
            ("ByHand", true),
            ("CheckHello", false),
            ("Above", false),
            ("Clone", false),
        ] {
            let found = can_use_component_supertrait(tcx, trait_named(tcx, name));
            assert_eq!(found.is_some(), is_check, "`{name}`");
        }
    });
}

// Property: a trait checks providers exactly when `IsProviderFor` is among its own supertraits with
//   the component left to a parameter of the trait.
// Concern: the provider trait of each component has that supertrait too, so an ordinary impl of a
//   provider would read as a check.
// Handled: a provider trait names its own component there.
#[test]
fn a_provider_trait_is_no_check_of_providers() {
    with_tcx(SHOP, |tcx| {
        for (name, is_check) in [
            ("CheckHello", true),
            ("__CheckApp", false),
            ("ByHand", false),
            ("Greeter", false),
            ("CanGreet", false),
            ("Clone", false),
        ] {
            let found = provider_check_supertrait(tcx, trait_named(tcx, name));
            assert_eq!(found.is_some(), is_check, "`{name}`");
        }
    });
}

// Property: an impl of another crate has no place.
#[test]
fn an_impl_of_a_dependency_has_no_place() {
    with_tcx(SHOP, |tcx| {
        let mut impls = impls_of(tcx, "DelegateComponent").into_iter();
        let foreign = impls.find(|impl_did| !impl_did.is_local());
        let foreign = foreign.expect("CGP wires its own tables");
        assert_eq!(impl_self_ty_span(tcx, foreign), None);
    });
}
