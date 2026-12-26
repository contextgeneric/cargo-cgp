//! `trait_ref_outside_binder` over bounds that the compiler collected.

use cargo_cgp_rustc_handle::trait_ref_outside_binder;
use cargo_cgp_rustc_testing::{bound_on, definition_of};
use rustc_middle::ty::TypeVisitableExt as _;

use crate::rustc_handle::support::with_subject;

/// A function for each place that a lifetime of a bound's own `for<'a>` can stand in.
const BOUNDS: &str = "\
    pub trait IsLent<T> {}\n\
    impl<S: ?Sized, T> IsLent<T> for S {}\n\
    pub fn in_self() where for<'a> &'a str: IsLent<u8> {}\n\
    pub fn in_argument() where for<'a> u8: IsLent<&'a str> {}\n\
    pub fn in_both() where for<'a> &'a str: IsLent<&'a str> {}\n\
    pub fn nowhere() where u8: IsLent<u8> {}";

// Property: the postcondition of `trait_ref_outside_binder`, over a lifetime in the type, in an
//   argument, in both, and in neither. The trait and the types stay as they are otherwise.
#[test]
fn a_bound_outside_its_binder_holds_none_of_its_lifetimes() {
    with_subject(BOUNDS, "Subject = (&'static str, u8)", |cx, tuple, _| {
        let types = cx.tcx.erase_and_anonymize_regions(tuple).tuple_fields();
        let (text, number) = (types[0], types[1]);
        for (name, bounded, expected) in [
            ("in_self", true, [text, number]),
            ("in_argument", true, [number, text]),
            ("in_both", true, [text, text]),
            ("nowhere", false, [number, number]),
        ] {
            let function = definition_of(cx.tcx, name);
            let clause = cx
                .tcx
                .clauses_of(function)
                .instantiate_identity(cx.tcx)
                .into_iter()
                .filter_map(|(clause, _)| clause.skip_norm_wip().as_trait_clause())
                .find(|clause| cx.tcx.item_name(clause.def_id()).as_str() == "IsLent")
                .expect("the function's bound");
            let inside = clause.skip_binder().trait_ref;
            assert_eq!(inside.has_escaping_bound_vars(), bounded, "`{name}`");

            let outside = trait_ref_outside_binder(cx.tcx, clause);
            assert!(!outside.has_escaping_bound_vars(), "`{name}`: {outside}");
            assert_eq!(outside, bound_on(cx.tcx, "IsLent", expected), "`{name}`");
        }
    });
}
