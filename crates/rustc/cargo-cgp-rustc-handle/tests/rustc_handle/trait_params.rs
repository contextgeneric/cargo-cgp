//! `CanListTraitParams` on the compiler's context.

use cargo_cgp_facts::CanListTraitParams as _;

use crate::rustc_handle::support::{trait_named, with_subject};

// Property: the parameters of a trait are those after `Self`, in the declared order with the
//   lifetimes first, and each says whether it is a type.
#[test]
fn the_parameters_of_a_trait_are_listed() {
    let items = "pub trait Mixed<'a, const N: usize, T> { fn go(&self, from: &'a T); }
                 pub trait Plain {}";
    with_subject(items, "Subject = u8", |cx, _, _| {
        let params = cx.trait_params(trait_named(cx.tcx, "Mixed"));
        let read: Vec<_> = params
            .iter()
            .map(|param| (param.name.as_str(), param.is_type))
            .collect();
        assert_eq!(read, [("'a", false), ("N", false), ("T", true)]);
        assert_eq!(cx.trait_params(trait_named(cx.tcx, "Plain")), []);
    });
}
