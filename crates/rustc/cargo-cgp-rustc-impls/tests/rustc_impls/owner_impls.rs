//! `CanFindOwnerImpl` on the compiler's context, over impls that the compiler collected.

use cargo_cgp_facts::CanFindOwnerImpl as _;

use crate::rustc_impls::support::{trait_named, with_subject};

/// A trait with an impl for one instance of `Store`, for `Vec<u8>`, for a reference to `Bare`, and
/// for every type that is `Marked`, as `Bare` is.
const PRICED: &str = "use std::marker::PhantomData;\n\
                      pub trait IsPriced {}\n\
                      pub trait Marked {}\n\
                      pub struct Store<T>(pub PhantomData<T>);\n\
                      pub struct Bare;\n\
                      impl Marked for Bare {}\n\
                      impl IsPriced for Store<u16> {}\n\
                      impl IsPriced for Vec<u8> {}\n\
                      impl IsPriced for &'static Bare {}\n\
                      impl<T: Marked> IsPriced for T {}";

/// Check whether the compiler's context finds an impl of `trait_name` that `owner` has of its own.
fn check_owner(trait_name: &str, owner: &str, expected: bool) {
    with_subject(PRICED, &format!("Subject = {owner}"), |cx, ty, _| {
        assert_eq!(
            cx.owner_has_impl_of(trait_named(cx.tcx, trait_name), ty),
            expected,
            "an impl of `{trait_name}` for `{owner}`"
        );
    });
}

// Property: an impl for one instance of a struct counts for each, whether this crate defines the
//   struct or another does.
#[test]
fn an_impl_for_one_instance_counts_for_every_other() {
    for owner in ["Store<u16>", "Store<u8>", "Vec<u8>", "Vec<Bare>"] {
        check_owner("IsPriced", owner, true);
    }
}

// Concern: `Bare` is `IsPriced` through the impl for every `Marked` type, and `&Bare` has an impl.
// Handled: neither impl is written for the struct `Bare`.
#[test]
fn an_impl_for_a_parameter_or_a_reference_is_not_the_structs_own() {
    check_owner("IsPriced", "Bare", false);
    check_owner("Marked", "Bare", true);
}

// Property: a type that is no struct, enum, or union has no impl of its own, a reference with an
//   impl included.
#[test]
fn a_type_of_another_kind_has_no_impl_of_its_own() {
    for owner in ["&'static Bare", "u8", "(Bare, Bare)"] {
        check_owner("IsPriced", owner, false);
    }
}

// Property: an impl of another crate counts.
#[test]
fn an_impl_of_another_crate_counts() {
    check_owner("Default", "String", true);
    check_owner("Default", "Bare", false);
}
