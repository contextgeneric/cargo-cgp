//! The rustc phrasings of an unmet `Copy` bound and of the function that asks for it.

use cargo_cgp_getters::{is_copy_bound_text, is_copy_value_note_text};

// Property: `is_copy_bound_text` holds for an unmet `Copy` bound's message, also for one on a type
//   inside a tuple, and not for another bound's or a bound whose trait only ends in `Copy` (its
//   doc).
#[test]
fn copy_bound_signal_matches_only_a_copy_bound() {
    for text in [
        "the trait bound `String: Copy` is not satisfied",
        "the trait bound `String: Copy` is not satisfied in `(String, u8)`",
        "the trait bound `<__Context__ as HasNameType>::Name: Copy` is not satisfied",
    ] {
        assert!(is_copy_bound_text(text), "{text}");
    }
    for text in [
        "the trait bound `String: Clone` is not satisfied",
        "the trait bound `String: MyCopy` is not satisfied",
        "the trait bound `String: Clone` is not satisfied in `(String, Copy)`",
        "the trait bound `String: Copy` is not satisfied by the type",
        "`String: Copy` is not satisfied",
    ] {
        assert!(!is_copy_bound_text(text), "{text}");
    }
}

// Property: `is_copy_value_note_text` holds for the note on a bound of a function `copy_value`,
//   with or without a path before the name, and not for one on another item (its doc).
#[test]
fn copy_value_signal_matches_only_that_function() {
    for text in [
        "required by a bound in `copy_value`",
        "required by a bound in `cgp::macro_prelude::copy_value`",
    ] {
        assert!(is_copy_value_note_text(text), "{text}");
    }
    for text in [
        "required by a bound in `Limits`",
        "required by a bound in `my_copy_value`",
        "required by this bound in `copy_value`",
    ] {
        assert!(!is_copy_value_note_text(text), "{text}");
    }
}
