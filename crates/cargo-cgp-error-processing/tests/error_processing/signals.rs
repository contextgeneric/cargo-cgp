//! The text signals, the stable rustc phrasings the emitter routes decisions on, over plain
//! strings. Each predicate is a *signal*, not a classification, so these pin the exact wordings it
//! matches and, as importantly, the near-misses it must not.

use cargo_cgp_error_processing::signals::is_rejected_variant_text;
use cargo_cgp_error_processing::{
    is_copy_bound_text, is_log_value_bound_text, is_missing_type_parameter_help_text,
    is_recursion_limit_help_text, is_untyped_raise_bound_text, mentions_orphan_param_text,
    unresolved_assoc_type, unresolved_type_in_module,
};

// Property: `is_copy_bound_text` holds for an unmet `Copy` bound's message, and not for another
//   bound's or a bound whose trait only ends in `Copy` (its doc).
#[test]
fn copy_bound_signal_matches_only_a_copy_bound() {
    assert!(is_copy_bound_text(
        "the trait bound `String: Copy` is not satisfied"
    ));
    assert!(!is_copy_bound_text(
        "the trait bound `String: Clone` is not satisfied"
    ));
    assert!(!is_copy_bound_text(
        "the trait bound `String: MyCopy` is not satisfied"
    ));
}

// Property: `mentions_orphan_param_text` holds only for the orphan phrasing naming a reserved
//   machinery parameter, neither alone (its doc).
#[test]
fn orphan_signal_needs_both_the_phrase_and_a_reserved_marker() {
    // The CGP macros emit `__Components__`/`__Table__`, so the reserved marker beside the coherence
    // phrasing identifies a namespace-orphan candidate.
    assert!(mentions_orphan_param_text(
        "type parameter `__Components__` must be used as an argument to some local type"
    ));
    // A genuine non-CGP orphan error carries the phrase but no reserved marker: not a candidate.
    assert!(!mentions_orphan_param_text(
        "type parameter `T` must be used as an argument to some local type"
    ));
    // The reserved marker alone, in an unrelated message, is not the orphan shape either.
    assert!(!mentions_orphan_param_text(
        "cannot find type `__Table__` in this scope"
    ));
}

// Property: `is_recursion_limit_help_text` holds for rustc's recursion-limit advice and not for
//   another message (its doc).
#[test]
fn recognizes_the_recursion_limit_help() {
    assert!(is_recursion_limit_help_text(
        "consider increasing the recursion limit by adding a `#![recursion_limit = \"256\"]` attribute to your crate (`ui`)"
    ));
    assert!(!is_recursion_limit_help_text(
        "the trait `Foo` is not implemented for `Bar`"
    ));
}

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

// Property: `unresolved_assoc_type` returns the associated type and the trait of rustc's
//   `cannot find associated type` message and `None` for any other message (its doc).
#[test]
fn reads_the_names_an_unresolved_associated_type_message_names() {
    assert_eq!(
        unresolved_assoc_type("cannot find associated type `Eror` in trait `HasErrorType`"),
        Some(("Eror", "HasErrorType"))
    );
    assert_eq!(
        unresolved_assoc_type("cannot find type `Eror` in this scope"),
        None
    );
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

// Property: `is_rejected_variant_text` holds for `#[derive(CgpData)]`'s rejection of a variant, in
//   both of its shapes, and not for a message that only starts like one (its doc).
// Concern: the signal pins `cgp`'s own message, so a rewording there would silently stop the drop
//   of the derive's follow-on; these are the two messages `cgp`'s `variant_shape_message` gives.
#[test]
fn rejected_variant_signal_matches_the_derives_two_shapes() {
    assert!(is_rejected_variant_text(
        "the variant `Rect` holds named fields, but a variant holds one unnamed field or none; move the fields into a payload struct, as `Rect(Rect)`"
    ));
    assert!(is_rejected_variant_text(
        "the variant `Rect` holds 2 unnamed fields, but a variant holds one unnamed field or none; move the fields into a payload struct, as `Rect(Rect)`"
    ));
    assert!(!is_rejected_variant_text(
        "the variant `Rect` holds named fields"
    ));
}

// Property: `is_untyped_raise_bound_text` holds for an unmet raise bound whose source is `_`, with
//   the trait named bare or by its path, and not for a raise bound with a source type or another
//   trait's bound over `_` (its doc).
#[test]
fn untyped_raise_signal_matches_only_a_raise_bound_over_an_unknown_source() {
    assert!(is_untyped_raise_bound_text(
        "the trait bound `__Context__: CanRaiseErrorWithContext<_>` is not satisfied"
    ));
    assert!(is_untyped_raise_bound_text(
        "the trait bound `Context: cgp::prelude::CanRaiseError<_>` is not satisfied"
    ));
    assert!(!is_untyped_raise_bound_text(
        "the trait bound `App: CanRaiseError<ParseIntError>` is not satisfied"
    ));
    assert!(!is_untyped_raise_bound_text(
        "the trait bound `App: CanWrapError<_>` is not satisfied"
    ));
}

// Property: `is_log_value_bound_text` holds for an unmet `LogValue` bound, by reference or held by
//   value, and not for another trait's bound (its doc).
#[test]
fn log_value_signal_matches_only_a_log_value_bound() {
    assert!(is_log_value_bound_text(
        "the trait bound `User: LogValue` is not satisfied"
    ));
    assert!(is_log_value_bound_text(
        "the trait bound `User: LogValue` is not satisfied in `User`"
    ));
    assert!(!is_log_value_bound_text(
        "the trait bound `User: Debug` is not satisfied"
    ));
}
