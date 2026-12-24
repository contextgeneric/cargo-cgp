//! What a `UseDyn` field must hold for a bound on it, and the facts that the answer rests on, over
//! impls that the compiler collected.

use cargo_cgp_bounds::{
    BoundHint, CanDecideDynBoundHint as _, CanPrintBound as _, CanReadDynProvider as _,
    CanRecognizeDynTrait as _, DynProvider,
};
use cargo_cgp_driver::resolve::query::RustcFactTypes;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, GenericArg};

use crate::driver::subject::{trait_named, with_subject};

/// `Shower` has a dyn trait that `#[derive_dyn]` generates. `DynBare` has an impl for `AsDyn` too,
/// and `Bare` has the form of a provider trait, but no macro wrote either. `Lender` takes a
/// lifetime ahead of its context, and `Plain` takes no type. `own::UseDyn` is the program's own
/// struct.
const SHOP: &str = "use cgp::core::component::{AsDyn, UseDyn};\n\
                    use cgp::core::field::types::Nil;\n\
                    #[cgp_component(Shower)]\n\
                    #[derive_dyn]\n\
                    pub trait CanShow<T> { fn show(&self, value: &T); }\n\
                    pub struct App;\n\
                    pub struct Shown;\n\
                    pub trait Bare<Context, T> {}\n\
                    pub trait DynBare<Context, T> {}\n\
                    impl<P, Context, T> DynBare<Context, T> for AsDyn<P> {}\n\
                    #[cgp_component(Lender)]\n\
                    pub trait CanLend<'a> { fn lend(&self, text: &'a str); }\n\
                    pub trait Plain {}\n\
                    pub mod own { pub struct UseDyn<Tag>(pub core::marker::PhantomData<Tag>); }";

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
            cx.dyn_bound_hint(leaf_ref, Some(parent_ref)),
            expected,
            "`{bound}` under `{provider}: {parent}`"
        );
        assert_eq!(cx.dyn_bound_hint(leaf_ref, None), None, "no parent");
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

// Property: an obligation on `UseDyn` has its trait, the tag of the field, and the first type
//   argument of the trait as its context, which a lifetime ahead of it does not shift.
#[test]
fn an_obligation_on_use_dyn_is_read_by_its_types() {
    let alias = "Subject = (UseDyn<u8>, u8, App, &'static u8)";
    with_subject(SHOP, alias, |cx, tuple, _| {
        let [provider, tag, context, reference] = tuple.tuple_fields()[..] else {
            panic!("the alias has four types");
        };
        let ty::Ref(lifetime, ..) = reference.kind() else {
            panic!("the last type is a reference");
        };
        let lender = trait_named(cx.tcx, "Lender");
        let args: [GenericArg<'_>; 3] = [provider.into(), lifetime.into(), context.into()];
        let obligation = ty::TraitRef::new(cx.tcx, lender, args);
        let expected = DynProvider::<RustcFactTypes<'_>> {
            provider_trait: lender,
            tag,
            context,
        };
        assert_eq!(cx.dyn_provider(obligation), Some(expected));
    });
}

// Property: an obligation on another type has no such parts, also where the program gave its own
//   struct the name, and neither has one whose trait takes no type.
#[test]
fn any_other_obligation_is_not_on_use_dyn() {
    let alias = "Subject = (UseDyn<u8>, own::UseDyn<u8>, Shown, u8, App)";
    with_subject(SHOP, alias, |cx, tuple, _| {
        let [use_dyn, own, shown, primitive, context] = tuple.tuple_fields()[..] else {
            panic!("the alias has five types");
        };
        let shower = trait_named(cx.tcx, "Shower");
        let on = |ty| ty::TraitRef::new(cx.tcx, shower, [ty, context, primitive]);
        assert!(cx.dyn_provider(on(use_dyn)).is_some());
        for other in [own, shown, primitive] {
            assert_eq!(cx.dyn_provider(on(other)), None, "`{other}`");
        }
        let plain = ty::TraitRef::new(cx.tcx, trait_named(cx.tcx, "Plain"), [use_dyn]);
        assert_eq!(cx.dyn_provider(plain), None);
    });
}

// Property: a trait is a dyn trait exactly when it has an impl for `AsDyn`, which a program can
//   write by hand too.
#[test]
fn a_dyn_trait_has_an_impl_for_as_dyn() {
    with_subject(SHOP, "Subject = (Shown, App, u8)", |cx, tuple, _| {
        for (name, expected) in [
            ("DynShower", true),
            ("DynBare", true),
            ("Shower", false),
            ("Bare", false),
        ] {
            let bound = ty::TraitRef::new(
                cx.tcx,
                trait_named(cx.tcx, name),
                tuple.tuple_fields().iter(),
            );
            assert_eq!(cx.is_generated_dyn_trait(bound), expected, "`{name}`");
        }
    });
}

// Property: a bound prints with the type that it is on, and its trait without it. An empty list
//   reads as its macro on either side, and a list with elements keeps the compiler's form.
#[test]
fn a_bound_prints_its_empty_lists_as_macros() {
    let check = |types: &str, expected: &str, expected_trait: &str| {
        with_subject(SHOP, &format!("Subject = ({types})"), |cx, tuple, _| {
            let bare = trait_named(cx.tcx, "Bare");
            let bound = ty::TraitRef::new(cx.tcx, bare, tuple.tuple_fields().iter());
            assert_eq!(with_forced_trimmed_paths!(cx.print_bound(bound)), expected);
            assert_eq!(
                with_forced_trimmed_paths!(cx.print_bound_trait(bound)),
                expected_trait
            );
        });
    };
    check(
        "Nil, App, Vec<Nil>",
        "Product![]: Bare<App, Vec<Product![]>>",
        "Bare<App, Vec<Product![]>>",
    );
    check(
        "Shown, App, Product![u8]",
        "Shown: Bare<App, Cons<u8, Nil>>",
        "Bare<App, Cons<u8, Nil>>",
    );
}
