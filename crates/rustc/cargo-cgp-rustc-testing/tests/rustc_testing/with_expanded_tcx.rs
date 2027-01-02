//! `with_expanded_tcx` and `with_resolved_tcx`: what their checks see of a source with an error,
//! and when a call fails.

use cargo_cgp_rustc_testing::{with_expanded_tcx, with_resolved_tcx};
use rustc_hir::def::DefKind;

// Property: the check runs once on a source whose names do not all resolve, after the macros
//   expanded it, and the compiler has reported the names by then.
#[test]
fn the_check_runs_beside_names_that_do_not_resolve() {
    let mut runs = 0;
    with_expanded_tcx(
        "use cgp::prelude::*;\n\
         #[cgp_component(Greeter)] pub trait CanGreet { fn greet(&self); }\n\
         pub struct Person(pub Missing);\n",
        |tcx| {
            runs += 1;
            let traits = tcx
                .hir_free_items()
                .filter(|item| tcx.def_kind(item.owner_id) == DefKind::Trait);
            assert_eq!(traits.count(), 2);
            assert!(tcx.dcx().has_errors().is_some());
        },
    );
    assert_eq!(runs, 1);
}

// Concern: the compiler gives up on a syntax error before it expands anything, and a test whose
// check never ran would pass.
// Handled: the call panics unless the check ran.
#[test]
#[should_panic(expected = "the source does not expand")]
fn a_source_with_a_syntax_error_fails_the_test() {
    with_expanded_tcx("pub fn size( {", |_| {});
}

// Property: the check runs on a source with a type error, whose names resolve.
#[test]
fn the_check_runs_beside_a_type_error() {
    let mut runs = 0;
    with_resolved_tcx("pub fn size() -> u8 { \"two\" }", |_| runs += 1);
    assert_eq!(runs, 1);
}

// Concern: a source that lacks an item by a slip expands all the same, so a test could pass over
// another program than it means.
// Handled: the call panics when a name does not resolve.
#[test]
#[should_panic(expected = "a name of the source does not resolve")]
fn a_source_with_an_unknown_name_fails_the_test() {
    with_resolved_tcx("pub struct Person(pub Missing);", |_| {});
}
