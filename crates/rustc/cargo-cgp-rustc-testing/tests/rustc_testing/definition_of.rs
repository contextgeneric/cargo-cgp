//! `definition_of`: the definition that it finds, and when a call fails.

use cargo_cgp_rustc_testing::{definition_of, with_tcx};
use rustc_hir::def::DefKind;

/// A program with two traits of one name.
const SOURCE: &str = "pub trait Greet {}\npub mod shop { pub trait Greet { fn greet(&self); } }\n\
                      pub mod mall {}\npub fn mall() {}";

// Property: the whole path tells a definition from another of its name, inside a module or a trait.
#[test]
fn a_definition_is_found_by_its_whole_path() {
    with_tcx(SOURCE, |tcx| {
        let inner = definition_of(tcx, "shop::Greet");
        assert_ne!(definition_of(tcx, "Greet"), inner);
        let function = definition_of(tcx, "shop::Greet::greet");
        assert_eq!(tcx.def_kind(function), DefKind::AssocFn);
        assert_eq!(tcx.parent(function), inner);
    });
}

// Concern: a module and a function can have one path, and a test could ask about the wrong one.
// Handled: the call panics when several definitions have the path.
#[test]
#[should_panic(expected = "one item is `mall`")]
fn a_path_of_two_definitions_fails_the_test() {
    with_tcx(SOURCE, |tcx| {
        definition_of(tcx, "mall");
    });
}

// Concern: a test could ask about nothing after a slip in a path.
// Handled: the call panics when no definition has the path.
#[test]
#[should_panic(expected = "no item is `Shop`")]
fn an_unknown_path_fails_the_test() {
    with_tcx(SOURCE, |tcx| {
        definition_of(tcx, "Shop");
    });
}
