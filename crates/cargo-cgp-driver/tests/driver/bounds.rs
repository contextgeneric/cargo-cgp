//! What the compiler's context answers about the parts of a bound.

use cargo_cgp_driver::resolve::query::RustcFactTypes;
use cargo_cgp_facts::{
    BoundParts, CanBuildObligation as _, CanReadBoundParts as _, CanReadImplObligations as _,
    CanReadProviderContext as _, CanReadTraitRef as _,
};
use rustc_middle::ty::TypeVisitableExt as _;

use crate::driver::causes::obligation;
use crate::driver::subject::{trait_named, with_subject};
use crate::driver::walked::clause;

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
        let context = cx.provider_context(bound).expect("a context");
        assert_eq!(context, cx.tcx.erase_and_anonymize_regions(types[1]));
        assert_ne!(context, types[1], "the context has a lifetime");
        let erased = cx.tcx.erase_and_anonymize_regions(bound);
        assert_eq!(cx.trait_ref_of(cx.obligation_of(bound)), erased);
        let without = obligation(cx, "IsPriced", &types[..1]);
        assert_eq!(cx.provider_context(without), None);
    });
}

// Property: a lifetime that a requirement is generic over stays in the type that it is on, and in
//   the context that it asks a provider to serve.
#[test]
fn a_bound_over_every_lifetime_keeps_the_lifetime() {
    let items = "pub struct View<'a>(pub &'a str);\n\
                 #[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 pub struct Plain;\n\
                 pub trait IsShown {}\n\
                 impl<P> IsShown for (P,)\n\
                 where P: for<'a> Greeter<View<'a>>, for<'a> View<'a>: CanGreet {}";
    with_subject(items, "Subject = (Plain,)", |cx, tuple, _| {
        let bounds = cx.impl_obligations(clause(cx, "IsShown", &[tuple]));
        let bounds = bounds.expect("an impl");
        let bound_of = |name| {
            let named = trait_named(cx.tcx, name);
            let bound = bounds.iter().find(|bound| bound.def_id() == named);
            cx.trait_ref_of(*bound.expect("a bound of the trait"))
        };
        let context = cx.provider_context(bound_of("Greeter")).expect("a context");
        assert!(context.has_escaping_bound_vars(), "{context}");
        let owner = cx.bound_parts(bound_of("CanGreet")).owner;
        assert!(owner.has_escaping_bound_vars(), "{owner}");
    });
}
