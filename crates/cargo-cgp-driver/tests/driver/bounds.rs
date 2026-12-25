//! What the compiler's context answers about the parts of a bound.

use cargo_cgp_driver::resolve::query::RustcFactTypes;
use cargo_cgp_facts::{BoundParts, CanReadBoundParts as _};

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
