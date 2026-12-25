//! What the compiler's context answers about the parts of a bound.

use cargo_cgp_driver::resolve::query::RustcFactTypes;
use cargo_cgp_facts::{
    BoundParts, CanBuildObligation as _, CanReadBoundParts as _, CanReadProviderContext as _,
    CanReadTraitRef as _,
};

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
