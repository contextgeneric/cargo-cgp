//! The entry that a program wrote by hand, over impls that the compiler collected.

use cargo_cgp_providers::{
    CanDecideHandWiring as _, CanFindProviderForImpl as _, WiringWithoutProviderFor,
};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, Upcast as _};

use crate::rustc_providers::support::{trait_named, with_subject};

/// `App` has a hand-written entry for a primitive and one for `Greeter`, and wires `Waver` by the
/// macro. `Service<u16>` wires `Greeter` by hand, and `Service<u8>` by the macro.
const SHOP: &str = "use cgp::core::component::{DelegateComponent, IsProviderFor};\n\
                    #[cgp_component(Greeter)]\n\
                    pub trait CanGreet { fn greet(&self); }\n\
                    #[cgp_component(Waver)]\n\
                    pub trait CanWave { fn wave(&self); }\n\
                    pub struct Hello;\n\
                    pub struct Wave;\n\
                    pub struct App;\n\
                    impl DelegateComponent<u8> for App { type Delegate = Wave; }\n\
                    impl DelegateComponent<GreeterComponent> for App { type Delegate = Hello; }\n\
                    delegate_components! { App { WaverComponent: Wave } }\n\
                    pub struct Service<T>(pub core::marker::PhantomData<T>);\n\
                    impl DelegateComponent<GreeterComponent> for Service<u16> {\n\
                        type Delegate = Hello;\n\
                    }\n\
                    delegate_components! { Service<u8> { GreeterComponent: Wave } }";

// Property: an impl of `IsProviderFor` counts for the instances that it is for. The macro writes
//   one for `Service<u8>` alone, so the entry of `Service<u16>` lacks it.
#[test]
fn the_impl_of_another_instance_does_not_count() {
    let alias = "Subject = (Service<u8>, Service<u16>, GreeterComponent, WaverComponent)";
    with_subject(SHOP, alias, |cx, tuple, _| {
        let [by_macro, by_hand, greeter, waver] = tuple.tuple_fields()[..] else {
            panic!("the alias has four types");
        };
        assert!(cx.has_provider_for_impl(by_macro, greeter));
        assert!(!cx.has_provider_for_impl(by_hand, greeter));
        assert!(!cx.has_provider_for_impl(by_macro, waver));
    });
}

/// Check the cause behind `failing`, where each is a trait with the types of its obligation and
/// the context is `App`. `expected` is the component with the provider that its entry names.
fn check_cause(failing: &[(&str, &str)], expected: Option<(&str, &str)>) {
    let lists: Vec<_> = failing.iter().map(|(_, types)| *types).collect();
    let alias = format!("Subject = (App, ({},),)", lists.join(", "));
    with_subject(SHOP, &alias, |cx, tuple, _| {
        let context = tuple.tuple_fields()[0];
        let clauses: Vec<ty::PolyTraitClause<'_>> = failing
            .iter()
            .zip(tuple.tuple_fields()[1].tuple_fields())
            .map(|((name, _), types)| {
                let trait_did = trait_named(cx.tcx, name);
                let trait_ref = ty::TraitRef::new(cx.tcx, trait_did, types.tuple_fields().iter());
                ty::Binder::dummy(trait_ref).upcast(cx.tcx)
            })
            .collect();
        let expected = expected.map(|(component, delegate)| WiringWithoutProviderFor {
            component: component.to_owned(),
            owner: "App".to_owned(),
            delegate: Some(delegate.to_owned()),
        });
        let found = with_forced_trimmed_paths!(cx.wiring_without_provider_for(&clauses, context));
        assert_eq!(found, expected, "{failing:?}");
    });
}

// Property: the cause is about the first `IsProviderFor` requirement on the context, past those on
//   a provider and those of another trait, and past an entry whose key is no component.
#[test]
fn the_requirement_on_the_context_is_the_cause() {
    let on_context = ("IsProviderFor", "(App, GreeterComponent, App, ())");
    let on_provider = ("IsProviderFor", "(Hello, GreeterComponent, App, ())");
    let of_another = ("Greeter", "(App, App)");
    let cause = Some(("GreeterComponent", "Hello"));
    check_cause(&[on_context], cause);
    check_cause(&[on_provider, of_another, on_context], cause);
    check_cause(&[on_provider, of_another], None);
}

// Property: a component that the macro wired has the impl, so it is no cause.
#[test]
fn a_component_wired_by_the_macro_is_no_cause() {
    let wired = ("IsProviderFor", "(App, WaverComponent, App, ())");
    check_cause(&[wired], None);
}

// Property: a requirement on a context over every lifetime is one on the context, whose lifetimes
//   are erased.
// Concern: the requirement names its lifetime by its own `for<'a>`, so its type would differ from
//   the context.
// Handled: the reader erases that lifetime with the others.
#[test]
fn a_requirement_over_every_lifetime_is_on_the_context() {
    let items = "use cgp::core::component::{DelegateComponent, IsProviderFor};\n\
                 #[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 pub struct Hello;\n\
                 pub struct View<'a>(pub &'a str);\n\
                 impl<'a> DelegateComponent<GreeterComponent> for View<'a> { type Delegate = Hello; }\n\
                 pub trait IsServed {}\n\
                 impl<T> IsServed for T\n\
                 where for<'a> View<'a>: IsProviderFor<GreeterComponent, View<'a>, ()> {}";
    with_subject(items, "Subject = View<'static>", |cx, view, _| {
        let tcx = cx.tcx;
        let served = tcx.all_impls(trait_named(tcx, "IsServed"));
        let requirement = served
            .flat_map(|impl_did| tcx.clauses_of(impl_did).clauses)
            .filter_map(|(clause, _)| clause.as_trait_clause())
            .find(|clause| clause.def_id() == trait_named(tcx, "IsProviderFor"))
            .expect("the impl has the bound");
        let context = tcx.erase_and_anonymize_regions(view);
        let found =
            with_forced_trimmed_paths!(cx.wiring_without_provider_for(&[requirement], context));
        let found = found.expect("the entry is written by hand");
        assert_eq!(found.component, "GreeterComponent");
        assert_eq!(found.delegate.as_deref(), Some("Hello"));
    });
}
