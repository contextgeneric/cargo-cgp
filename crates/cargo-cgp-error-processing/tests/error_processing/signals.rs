//! The text signals, the stable rustc phrasings the emitter routes decisions on, over plain
//! strings. Each predicate is a *signal*, not a classification, so these pin the exact wordings it
//! matches and, as importantly, the near-misses it must not.

use cargo_cgp_error_processing::signals::is_rejected_variant_text;
use cargo_cgp_error_processing::{
    explain_footer_codes, explain_list_text, explain_pointer_text, invokes_macro,
    is_copy_bound_text, is_explain_footer_text, is_explain_list_text, is_log_value_bound_text,
    is_method_bounds_text, is_method_probe_advice_text, is_missing_type_parameter_help_text,
    is_question_mark_cascade_text, is_recursion_limit_help_text, is_untyped_raise_bound_text,
    mentions_orphan_param_text, mentions_wiring_text, overflow_requirement_rest,
    unresolved_assoc_type, unresolved_type_in_module, unresolved_type_name,
};

// Property: `mentions_wiring_text` holds for a message naming `CanUseComponent`, `IsProviderFor`,
//   or `HasField`, and not for one naming none of them (its doc).
#[test]
fn wiring_signal_matches_each_wiring_trait_and_nothing_else() {
    assert!(mentions_wiring_text(
        "the trait bound `App: CanUseComponent<GreeterComponent>` is not satisfied"
    ));
    assert!(mentions_wiring_text(
        "required for `GreetHello` to implement `IsProviderFor<GreeterComponent, App>`"
    ));
    // A use-site `E0599` names the missing `HasField` leaf but no
    // `CanUseComponent`/`IsProviderFor`, so `HasField` makes it a candidate.
    assert!(mentions_wiring_text(
        "doesn't satisfy `_: HasField<Symbol!(\"name\")>`"
    ));
    assert!(!mentions_wiring_text("mismatched types"));
}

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

// Property: `is_method_bounds_text` holds for the method-bounds `E0599` and not for the
//   resolution-class `E0599` (its doc).
#[test]
fn method_bounds_signal_tells_the_two_e0599_shapes_apart() {
    assert!(is_method_bounds_text(
        "the method `greet` exists for struct `Person`, but its trait bounds were not satisfied"
    ));
    // A resolution-class `E0599` must not match: running the resolver on it re-enters the
    // diagnostic context and aborts the compiler.
    assert!(!is_method_bounds_text(
        "no variant named `Blue` found for enum `Color`"
    ));
}

// Property: `is_method_probe_advice_text` holds for each artifact of the method probe its doc
//   lists, and not for rustc's other suggestions or the unmet bound the diagnostic names (its doc).
#[test]
fn method_probe_advice_signal_matches_each_artifact() {
    assert!(is_method_probe_advice_text(
        "this is an associated function, not a method"
    ));
    assert!(is_method_probe_advice_text(
        "found the following associated functions; to be used as methods, functions must have a `self` parameter"
    ));
    assert!(is_method_probe_advice_text(
        "the candidate is defined in the trait `PairFormatter`"
    ));
    assert!(is_method_probe_advice_text(
        "the candidates are defined in the trait `PairFormatter`"
    ));
    // The structured suggestion's message, dropped while rustc's other suggestions stay.
    assert!(is_method_probe_advice_text(
        "use associated function syntax instead"
    ));
    assert!(!is_method_probe_advice_text(
        "the following trait defines an item `describe`, perhaps you need to restrict type parameter `Value` with it:"
    ));
    // The real unmet bound the same diagnostic carries is not probe advice: it must survive.
    assert!(!is_method_probe_advice_text(
        "trait bound `App: HasField<Symbol!(\"separator\")>` was not satisfied"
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

// Property: `is_question_mark_cascade_text` holds for rustc's `?` wording and not for another
//   message (its doc).
#[test]
fn question_mark_signal_matches_rustc_try_wording() {
    assert!(is_question_mark_cascade_text(
        "the `?` operator can only be applied to values that implement `Try`"
    ));
    assert!(!is_question_mark_cascade_text("mismatched types"));
}

// Property: `is_explain_footer_text` holds for both footer forms and not for a note that mentions
//   an error (its doc).
#[test]
fn recognizes_the_explain_footer_lines() {
    assert!(is_explain_footer_text(
        "Some errors have detailed explanations: E0277, E0599."
    ));
    assert!(is_explain_footer_text(
        "For more information about this error, try `rustc --explain E0277`."
    ));
    assert!(is_explain_footer_text(
        "For more information about an error, try `rustc --explain E0271`."
    ));
    // A note that merely mentions an error is not the footer.
    assert!(!is_explain_footer_text(
        "note: required for `App` to implement `CanGreet`"
    ));
}

// Property: `explain_footer_codes` returns every code of the list form and the single code of the
//   pointer form, in order (its doc).
#[test]
fn reads_the_codes_a_footer_line_names() {
    assert_eq!(
        explain_footer_codes("Some errors have detailed explanations: E0277, E0599."),
        vec!["E0277", "E0599"]
    );
    assert_eq!(
        explain_footer_codes("For more information about this error, try `rustc --explain E0277`."),
        vec!["E0277"]
    );
    assert_eq!(
        explain_footer_codes("Some errors have detailed explanations: E0271."),
        vec!["E0271"]
    );
}

/// The guard the rebuild keys on: a footer always names a code, so parsing none means the wording
/// moved. The emitter leaves such a footer alone rather than rebuilding it out of existence.
// Property: a footer line whose wording moved yields no codes, the signal the rebuild keys on to
//   leave the footer alone (`explain_footer_codes`'s doc).
#[test]
fn yields_no_codes_when_the_wording_moved() {
    assert!(explain_footer_codes("Some errors have detailed explanations:").is_empty());
    assert!(
        explain_footer_codes("For more information about this error, see the manual.").is_empty()
    );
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

// Property: for all paths p and names n, `invokes_macro(p, n)` holds exactly when the last segment
//   of p is n (its doc).
#[test]
fn a_macro_is_named_by_the_last_segment_of_its_path() {
    // A bare call, and a call written by its path.
    assert!(invokes_macro("check_components", "check_components"));
    assert!(invokes_macro(
        "cgp::prelude::delegate_and_check_components",
        "delegate_and_check_components"
    ));
    // A macro whose name only ends the same way is another macro, as is a path the name only ends.
    assert!(!invokes_macro("table_check_components", "check_components"));
    assert!(!invokes_macro(
        "delegate_and_check_components",
        "check_components"
    ));
    assert!(!invokes_macro(
        "my::table_check_components",
        "check_components"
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

// Property: `is_explain_list_text` holds for the list footer line and not for the pointer line
//   (its doc).
#[test]
fn tells_the_list_footer_line_from_the_pointer_line() {
    assert!(is_explain_list_text(
        "Some errors have detailed explanations: E0277, E0599."
    ));
    assert!(!is_explain_list_text(
        "For more information about an error, try `rustc --explain E0277`."
    ));
}

// Property: the footer lines the writers build are rustc's own text, as `print_error_count` in
//   `rustc_errors` formats them, and for all codes the reader returns what the writer was given.
#[test]
fn writes_the_footer_lines_as_rustc_does_and_reads_them_back() {
    let codes = vec!["E0277".to_owned(), "E0599".to_owned()];
    let list = explain_list_text(&codes);
    assert_eq!(
        list,
        "Some errors have detailed explanations: E0277, E0599."
    );
    assert!(is_explain_footer_text(&list));
    assert_eq!(explain_footer_codes(&list), codes);

    let only = explain_pointer_text("E0277", true);
    assert_eq!(
        only,
        "For more information about this error, try `rustc --explain E0277`."
    );
    assert_eq!(explain_footer_codes(&only), vec!["E0277"]);

    let first = explain_pointer_text("E0277", false);
    assert_eq!(
        first,
        "For more information about an error, try `rustc --explain E0277`."
    );
    assert_eq!(explain_footer_codes(&first), vec!["E0277"]);
}

// Property: `overflow_requirement_rest` returns the text after rustc's overflow lead, the
//   requirement with its closing backtick, and `None` for any other message (its doc).
#[test]
fn reads_the_rest_of_an_overflow_message() {
    assert_eq!(
        overflow_requirement_rest("overflow evaluating the requirement `Person: CanGreet`"),
        Some("Person: CanGreet`")
    );
    assert_eq!(overflow_requirement_rest("mismatched types"), None);
}

// Property: `unresolved_type_name` returns the name of rustc's `cannot find type` message and
//   `None` for another kind of item or another message (its doc).
#[test]
fn reads_the_name_an_unresolved_type_message_names() {
    assert_eq!(
        unresolved_type_name("cannot find type `Error` in this scope"),
        Some("Error")
    );
    assert_eq!(
        unresolved_type_name("cannot find trait `Error` in this scope"),
        None
    );
    assert_eq!(
        unresolved_type_name("cannot find type `Error` in module `app`"),
        None
    );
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
