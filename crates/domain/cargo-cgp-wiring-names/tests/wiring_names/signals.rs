//! The rustc phrasings about a name that does not resolve.

use cargo_cgp_wiring_names::{is_missing_type_parameter_help_text, unresolved_type_in_module};

// Property: `is_missing_type_parameter_help_text` holds for that suggestion and not for rustc's
//   other help on an unresolved name (its doc).
#[test]
fn the_missing_type_parameter_signal_matches_only_that_help() {
    assert!(is_missing_type_parameter_help_text(
        "you might be missing a type parameter"
    ));
    assert!(!is_missing_type_parameter_help_text(
        "a struct with a similar name exists"
    ));
    assert!(!is_missing_type_parameter_help_text(
        "consider importing this struct"
    ));
}

// Property: `unresolved_type_in_module` returns the type and the module of rustc's `cannot find
// type … in module …` message, the form a qualified path gets, and nothing for the in-scope form.
#[test]
fn unresolved_type_in_module_reads_the_qualified_form() {
    assert_eq!(
        unresolved_type_in_module("cannot find type `GreeterComponent` in module `crate::facade`"),
        Some(("GreeterComponent", "crate::facade")),
    );
    assert_eq!(
        unresolved_type_in_module("cannot find type `GreeterComponent` in this scope"),
        None,
    );
}
