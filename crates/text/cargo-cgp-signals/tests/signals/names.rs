//! Tests for the subjects read out of rustc's messages.

use cargo_cgp_signals::{overflow_requirement_rest, unresolved_type_name};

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
