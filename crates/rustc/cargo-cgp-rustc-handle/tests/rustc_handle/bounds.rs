//! `CanReadBoundParts` on the compiler's context.

use cargo_cgp_facts::{BoundParts, CanReadBoundParts as _};
use cargo_cgp_rustc_handle::RustcFactTypes;
use cargo_cgp_rustc_testing::bound_on;

use crate::rustc_handle::support::{trait_named, with_subject};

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
        assert_eq!(cx.bound_parts(bound_on(cx.tcx, "IsLent", types)), expected);
    });
}
