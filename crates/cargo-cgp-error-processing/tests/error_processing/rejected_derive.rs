//! Tests for [`follows_rejected_derive`], which decides whether a failure only restates the error
//! of a `#[derive(CgpData)]` that rejected a variant.
//!
//! Property: for all causes c and names r, `follows_rejected_derive(&c, &r)` holds exactly when c
//!   is non-empty and every cause's leaf is a `DataTraitUnimplemented` whose owner's name, without
//!   its module path and its generic arguments, is in r.
//! The cases take one input per class: the follow-on itself, an empty list, a mixed list, an owner
//! outside r, a generic owner, and an owner printed with its path.

use cargo_cgp_error_processing::{
    Bound, Cause, Causes, DataTraitUnimplemented, DeriveFix, Leaf, follows_rejected_derive,
};

/// A missing `trait_name` on `owner`, the leaf a failed derive leaves behind.
fn missing(owner: &str, trait_name: &str) -> Leaf {
    Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
        owner: owner.to_owned(),
        trait_name: trait_name.to_owned(),
        derive: DeriveFix(None),
    })
}

/// The causes of `leaves`, each reached by an empty path.
fn causes(leaves: Vec<Leaf>) -> Causes {
    leaves
        .into_iter()
        .map(|leaf| Cause {
            leaf,
            paths: Vec::new(),
        })
        .collect()
}

fn rejected() -> Vec<String> {
    vec!["Shape".to_owned()]
}

#[test]
fn data_traits_missing_from_a_rejected_enum_restate_its_derive() {
    let causes = causes(vec![
        missing("Shape", "HasFields"),
        missing("Shape", "HasExtractorRef"),
    ]);
    assert!(follows_rejected_derive(&causes, &rejected()));
}

// Concern: a failure without causes could count as restating every derive.
// Handled: an empty list never restates one.
#[test]
fn no_causes_restate_no_derive() {
    assert!(!follows_rejected_derive(&causes(Vec::new()), &rejected()));
}

// Concern: dropping a failure with a cause of its own beside the follow-on would hide that cause.
// Handled: a cause of another kind keeps the failure.
#[test]
fn a_cause_of_another_kind_keeps_the_failure() {
    let causes = causes(vec![
        missing("Shape", "HasFields"),
        Leaf::Bound(Bound {
            summary: "Square: HasArea".to_owned(),
            fix: cargo_cgp_error_processing::BoundFix::default(),
        }),
    ]);
    assert!(!follows_rejected_derive(&causes, &rejected()));
}

#[test]
fn a_data_trait_missing_from_another_enum_keeps_the_failure() {
    let causes = causes(vec![missing("Tile", "HasFields")]);
    assert!(!follows_rejected_derive(&causes, &rejected()));
}

// Concern: rustc prints the owner with its module path when two types share its name, so a
// comparison of the whole string would miss the rejected enum's own follow-on.
// Handled: the owner matches by its last path segment.
#[test]
fn an_owner_printed_with_its_path_matches_by_its_name() {
    let causes = causes(vec![missing("crate::shapes::Shape", "HasFields")]);
    assert!(follows_rejected_derive(&causes, &rejected()));
}

#[test]
fn a_generic_owner_matches_by_its_name() {
    let causes = causes(vec![missing("Shape<u32>", "HasFields")]);
    assert!(follows_rejected_derive(&causes, &rejected()));
}
