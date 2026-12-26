//! The rustc phrasings of a `?` that cannot convert its error, of an unmet raise bound, and of an
//! unmet `LogValue` bound.

use cargo_cgp_body_mistakes::{
    is_question_mark_conversion_text, is_untyped_raise_bound_text, unlogged_type_in_text,
};

// Property: `is_question_mark_conversion_text` holds for a `?` whose error has no `From`
//   conversion, whatever type it converts into, and not for rustc's other error about a `?` (its
//   doc).
#[test]
fn question_mark_signal_matches_only_a_failed_conversion() {
    assert!(is_question_mark_conversion_text(
        "`?` couldn't convert the error to `<__Context__ as HasErrorType>::Error`"
    ));
    assert!(is_question_mark_conversion_text(
        "`?` couldn't convert the error to `String`"
    ));
    assert!(!is_question_mark_conversion_text(
        "the `?` operator can only be applied to values that implement `Try`"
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

// Property: `unlogged_type_in_text` gives the type of an unmet `LogValue` bound, by reference or
//   held by value, with the trait named bare or by its path, and nothing for the bound of another
//   trait, also of one whose name ends the same.
#[test]
fn log_value_signal_gives_the_type_of_a_log_value_bound() {
    for (text, expected) in [
        (
            "the trait bound `User: LogValue` is not satisfied",
            Some("User"),
        ),
        (
            "the trait bound `User: LogValue` is not satisfied in `User`",
            Some("User"),
        ),
        (
            "the trait bound `Option<&str>: cgp::prelude::LogValue` is not satisfied",
            Some("Option<&str>"),
        ),
        (
            "the trait bound `<__Context__ as HasUserType>::User: LogValue` is not satisfied",
            Some("<__Context__ as HasUserType>::User"),
        ),
        ("the trait bound `User: Debug` is not satisfied", None),
        ("the trait bound `User: MyLogValue` is not satisfied", None),
        ("the trait bound `LogValue: Debug` is not satisfied", None),
        ("mismatched types", None),
    ] {
        assert_eq!(unlogged_type_in_text(text), expected, "{text}");
    }
}
