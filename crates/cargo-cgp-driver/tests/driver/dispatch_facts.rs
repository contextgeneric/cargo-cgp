//! What the compiler's context answers about a bound below a dispatch walk, about the traits that
//! are dispatched, and about a bound on a provider.

use cargo_cgp_dispatch::{
    BoundParts, CanReadBoundParts as _, CanReadProviderBound as _, CanRecognizeAutoDispatch as _,
    CanRecognizeUseContext as _,
};
use cargo_cgp_driver::resolve::query::RustcFactTypes;

use crate::driver::causes::obligation;
use crate::driver::subject::{trait_named, with_subject};

// Property: a bound has the trait that it asks for and the type that it is on, without its
//   lifetimes, whatever arguments the trait takes.
#[test]
fn a_bound_has_its_trait_and_its_type() {
    let items = "pub trait IsLent<T> {}";
    with_subject(items, "Subject = (&'static str, u8)", |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let expected = BoundParts::<RustcFactTypes<'_>> {
            trait_did: trait_named(cx.tcx, "IsLent"),
            owner: cx.tcx.erase_and_anonymize_regions(types[0]),
        };
        assert_ne!(expected.owner, types[0], "the type has a lifetime");
        assert_eq!(cx.bound_parts(obligation(cx, "IsLent", types)), expected);
    });
}

// Property: a trait is dispatched by `#[cgp_auto_dispatch]` exactly when an impl for a parameter
//   asks for a walk. Neither trait of a component is, although `#[derive_dispatch]` gives it a
//   walk, and neither is a walk or a trait with another impl for every type.
#[test]
fn only_a_trait_with_an_impl_over_a_walk_is_dispatched() {
    let items = "#[cgp_auto_dispatch]\n\
                 pub trait HasArea { fn area(&self) -> f64; }\n\
                 #[cgp_component(Encoder)]\n\
                 #[derive_dispatch]\n\
                 pub trait CanEncode<T> { fn encode(&self, #[dispatch] value: &T) -> String; }\n\
                 pub trait IsMarked {}\n\
                 impl<T: HasArea> IsMarked for T {}";
    with_subject(items, "Subject = u8", |cx, _, _| {
        for (name, expected) in [
            ("HasArea", true),
            ("__CgpDispatchWalk__HasArea__area", false),
            ("CanEncode", false),
            ("Encoder", false),
            ("IsMarked", false),
            ("Clone", false),
        ] {
            let found = cx.is_auto_dispatch_trait(trait_named(cx.tcx, name));
            assert_eq!(found, expected, "`{name}`");
        }
    });
}

// Property: exactly the `UseContext` of CGP stands for the context.
#[test]
fn only_the_use_context_of_cgp_stands_for_the_context() {
    let items = "pub mod own { pub struct UseContext; }\npub struct App;";
    for (ty, expected) in [
        ("cgp::core::component::UseContext", true),
        ("own::UseContext", false),
        ("App", false),
        ("&'static cgp::core::component::UseContext", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, ty, _| {
            assert_eq!(cx.is_use_context(ty), expected, "`{ty}`");
        });
    }
}

// Property: a bound on a provider is an obligation for the first type that its trait takes, past a
//   lifetime of the component, with every lifetime erased. A trait without a type has no context.
#[test]
fn a_bound_on_a_provider_names_its_context() {
    let items = "pub struct Lent<'a>(pub &'a str);\n\
                 #[cgp_component(BookReader)]\n\
                 pub trait CanReadBook<'a, T> { fn read(&self, value: &'a T); }\n\
                 pub struct ReadIt;\n\
                 pub trait IsPriced {}";
    let alias = "Subject = (ReadIt, Lent<'static>, u8)";
    with_subject(items, alias, |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let bound = obligation(cx, "BookReader", types);
        let (asked, context) = cx.provider_bound(bound).expect("a context");
        assert_eq!(context, cx.tcx.erase_and_anonymize_regions(types[1]));
        assert_ne!(context, types[1], "the context has a lifetime");
        let erased = cx.tcx.erase_and_anonymize_regions(bound);
        assert_eq!(asked.skip_binder().trait_ref, erased);
        let without = obligation(cx, "IsPriced", &types[..1]);
        assert_eq!(cx.provider_bound(without), None);
    });
}
