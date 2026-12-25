//! The key that a near miss without a parameter's segment should be written as, over a program
//! given as a list.
//!
//! `key_segment.rs` holds the choice over every combination of its facts, and these tests hold
//! which facts the program gives it.

use cargo_cgp_wiring::{CanDecideMissingSegment as _, KeySegment};

use crate::wiring::fact_cx::TestTy::{self, Named, Param, Path};
use crate::wiring::fact_cx::{APP, DRAWER, OTHER, TestFactCx, UNSPELLED, entry};

const THIN: TestTy = Named("Thin");
const BOLD: TestTy = Named("Bold");
const CIRCLE: TestTy = Named("Circle");
const SQUARE: TestTy = Named("Square");

/// The path that `App` lacks, and the near miss of it that lacks the style.
const MISSING: TestTy = Path(&[DRAWER, THIN, CIRCLE]);
const SIMILAR: &str = "@DrawerComponent.Circle";

/// The key that `similar` should be written as for the path `missing`, beside an entry of `table`
/// for `key`.
fn segment_beside(
    table: TestTy,
    key: TestTy,
    missing: TestTy,
    similar: &str,
) -> Option<KeySegment> {
    let entries = vec![entry(table, key)];
    TestFactCx { entries }.near_miss_segment(APP, missing, similar)
}

/// The key with a generic style.
fn generic_style() -> Option<KeySegment> {
    Some(KeySegment {
        param: "Style".to_owned(),
        key: "@DrawerComponent.<Style> Style.Circle".to_owned(),
    })
}

// Property: the style is written generic beside every key that gives the same shape no other
//   concrete style: one of another length, one that is no path, one with a generic style, one that
//   differs at another place or at two, and one of another table.
#[test]
fn the_lacking_segment_is_written_generic() {
    for (table, key) in [
        (APP, Path(&[DRAWER, CIRCLE])),
        (APP, DRAWER),
        (APP, Path(&[DRAWER, Param("S"), CIRCLE])),
        (APP, Path(&[DRAWER, THIN, SQUARE])),
        (APP, Path(&[DRAWER, BOLD, SQUARE])),
        (OTHER, Path(&[DRAWER, BOLD, CIRCLE])),
    ] {
        assert_eq!(
            segment_beside(table, key, MISSING, SIMILAR),
            generic_style(),
            "beside {key:?} of {table:?}"
        );
    }
}

// Property: beside a key that gives the same shape another concrete style, no key is written, since
//   the generic one would overlap it.
#[test]
fn a_concrete_key_beside_it_leaves_the_segment_out() {
    let concrete = Path(&[DRAWER, BOLD, CIRCLE]);
    assert_eq!(segment_beside(APP, concrete, MISSING, SIMILAR), None);
}

// Property: no key is written for a type that is no path, for a path without a spelling, and for a
//   path under a component without parameters.
#[test]
fn a_path_without_parameters_or_a_spelling_gets_no_key() {
    let near = Path(&[DRAWER, CIRCLE]);
    for (missing, similar) in [
        (DRAWER, SIMILAR),
        (Path(&[DRAWER, UNSPELLED, CIRCLE]), SIMILAR),
        (
            Path(&[Named("GreeterComponent"), THIN, CIRCLE]),
            "@GreeterComponent.Circle",
        ),
    ] {
        assert_eq!(
            segment_beside(APP, near, missing, similar),
            None,
            "for {missing:?}"
        );
    }
}
