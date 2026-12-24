//! The entry that a program wrote by hand, over impls that the compiler collected.

use cargo_cgp_driver::resolve::classify::wiring_without_provider_for;
use cargo_cgp_leaf::Leaf;
use cargo_cgp_providers::WiringWithoutProviderFor;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, Upcast as _};

use crate::driver::subject::{trait_named, with_subject};

/// `App` has a hand-written entry for a primitive and one for `Greeter`, and wires `Waver` by the
/// macro.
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
                    delegate_components! { App { WaverComponent: Wave } }";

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
        let expected = expected.map(|(component, delegate)| {
            Leaf::WiringWithoutProviderFor(WiringWithoutProviderFor {
                component: component.to_owned(),
                owner: "App".to_owned(),
                delegate: Some(delegate.to_owned()),
            })
        });
        let found =
            with_forced_trimmed_paths!(wiring_without_provider_for(cx.tcx, &clauses, context));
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
