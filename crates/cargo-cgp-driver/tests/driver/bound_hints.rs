//! What a `UseDyn` field must hold for a bound on it, over impls that the compiler collected.

use cargo_cgp_bounds::BoundHint;
use cargo_cgp_driver::resolve::classify::dyn_bound_hint;
use rustc_middle::ty;

use crate::driver::subject::{trait_named, with_subject};

/// `Shower` has a dyn trait that `#[derive_dyn]` generates. `DynBare` has an impl for `AsDyn` too,
/// and `Bare` has the form of a provider trait, but no macro wrote either.
const SHOP: &str = "use cgp::core::component::{AsDyn, UseDyn};\n\
                    use cgp::core::field::types::Nil;\n\
                    #[cgp_component(Shower)]\n\
                    #[derive_dyn]\n\
                    pub trait CanShow<T> { fn show(&self, value: &T); }\n\
                    pub struct App;\n\
                    pub struct Shown;\n\
                    pub trait Bare<Context, T> {}\n\
                    pub trait DynBare<Context, T> {}\n\
                    impl<P, Context, T> DynBare<Context, T> for AsDyn<P> {}";

/// Check the hint for the bound `Shown: bound<App, value>` that an impl of `provider: parent<App,
/// value>` puts on a field's value.
fn check_hint(bound: &str, provider: &str, parent: &str, value: &str, expected: Option<BoundHint>) {
    let alias = format!("Subject = (Shown, {provider}, App, {value})");
    with_subject(SHOP, &alias, |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let obligation = |name, owner| {
            let trait_did = trait_named(cx.tcx, name);
            ty::TraitRef::new(cx.tcx, trait_did, [owner, types[2], types[3]])
        };
        let leaf_ref = obligation(bound, types[0]);
        let parent_ref = obligation(parent, types[1]);
        assert_eq!(
            dyn_bound_hint(cx.tcx, leaf_ref, Some(parent_ref)),
            expected,
            "`{bound}` under `{provider}: {parent}`"
        );
        assert_eq!(dyn_bound_hint(cx.tcx, leaf_ref, None), None, "no parent");
    });
}

/// A `UseDyn` provider that reads the field `shower`.
const BY_NAME: &str = "UseDyn<Symbol!(\"shower\")>";

// Property: the hint names the field, the dyn trait with its arguments, an empty list as its macro,
//   and the consumer trait.
#[test]
fn a_named_field_must_hold_the_dyn_trait() {
    for (value, shown) in [("u8", "u8"), ("Nil", "Product![]")] {
        let hint = BoundHint::DynField {
            field: "shower".to_owned(),
            dyn_trait: format!("DynShower<App, {shown}>"),
            consumer: "CanShow".to_owned(),
        };
        check_hint("DynShower", BY_NAME, "Shower", value, Some(hint));
    }
}

// Property: no hint is given under another provider, for a bound on a trait that is no dyn trait,
//   for a tag that spells no name, or for a component without a consumer trait.
#[test]
fn any_other_bound_gets_no_hint() {
    check_hint("DynShower", "Shown", "Shower", "u8", None);
    check_hint("Bare", BY_NAME, "Shower", "u8", None);
    check_hint("DynShower", "UseDyn<u8>", "Shower", "u8", None);
    check_hint("DynBare", BY_NAME, "Bare", "u8", None);
}
