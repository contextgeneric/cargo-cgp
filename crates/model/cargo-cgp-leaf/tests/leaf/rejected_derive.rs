//! Tests for [`follows_rejected_derive`], which decides whether a failure only restates the error
//! of a `#[derive(CgpData)]` that rejected a variant.
//!
//! Property: for all causes c and paths r, `follows_rejected_derive(&c, &r)` holds exactly when c
//! is non-empty and every cause's leaf is a `DataTraitUnimplemented` whose owner, without its
//! generic arguments, is in r. The cases take one input per class: the follow-on itself, an empty
//! list, a mixed list, and owners inside and outside r, with and without a path and arguments.

use cargo_cgp_bounds::Bound;
use cargo_cgp_data::DataTraitUnimplemented;
use cargo_cgp_leaf::{Leaf, follows_rejected_derive};

use super::support::Cause;

/// A missing `trait_name` on `owner`, the leaf a failed derive leaves behind.
fn missing(owner: &str, trait_name: &str) -> Leaf {
    Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
        owner: owner.to_owned(),
        trait_name: trait_name.to_owned(),
        derive: None,
    })
}

/// The causes of `leaves`, each reached by an empty path.
fn causes(leaves: Vec<Leaf>) -> Vec<Cause> {
    let cause = |leaf| Cause {
        leaf,
        paths: Vec::new(),
    };
    leaves.into_iter().map(cause).collect()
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
            fix: None,
        }),
    ]);
    assert!(!follows_rejected_derive(&causes, &rejected()));
}

// Concern: two enums can share a name, and rustc then prints each with its path. The path of an
//   item in a method of a trait impl begins with a type in brackets, as generic arguments do.
// Handled: the whole path is compared, and only what stands behind it is left out.
#[test]
fn an_owner_is_compared_by_its_whole_path() {
    for (path, owner, expected) in [
        ("Shape", "Tile", false),
        ("Shape", "Shapes", false),
        ("Shape", "Shape<u32>", true),
        ("Shape", "Shape<Shape>", true),
        ("Shape", "Tile<Shape>", false),
        ("shapes::Shape", "shapes::Shape", true),
        ("shapes::Shape", "shapes::Shape<tiles::Shape<u8>>", true),
        ("shapes::Shape", "tiles::Shape", false),
        ("shapes::Shape", "tiles::Shape<shapes::Shape>", false),
        (
            "<App as CanRun>::run::Shape",
            "<App as CanRun>::run::Shape",
            true,
        ),
        (
            "<App as CanRun>::run::Shape",
            "<App as CanRun>::run::Shape<u8>",
            true,
        ),
        (
            "<App as CanRun>::run::Shape",
            "<App as CanRun>::walk::Shape",
            false,
        ),
    ] {
        let causes = causes(vec![missing(owner, "HasFields")]);
        let found = follows_rejected_derive(&causes, &[path.to_owned()]);
        assert_eq!(found, expected, "`{owner}` for `{path}`");
    }
}

// Concern: a check can lack a trait on a rejected enum and on another enum of its name.
// Handled: each cause has to be on a rejected one.
#[test]
fn a_cause_on_another_enum_beside_the_rejected_one_keeps_the_failure() {
    let causes = causes(vec![
        missing("shapes::Shape", "HasFields"),
        missing("tiles::Shape", "HasFields"),
    ]);
    let rejected = |paths: &[&str]| {
        paths
            .iter()
            .map(|&path| path.to_owned())
            .collect::<Vec<_>>()
    };
    assert!(!follows_rejected_derive(
        &causes,
        &rejected(&["shapes::Shape"])
    ));
    let both = rejected(&["shapes::Shape", "tiles::Shape"]);
    assert!(follows_rejected_derive(&causes, &both));
}
