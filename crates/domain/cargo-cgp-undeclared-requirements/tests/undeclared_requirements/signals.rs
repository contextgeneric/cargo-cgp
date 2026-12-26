//! The rustc phrasings about an associated type that its trait does not declare, and about a bound
//! that does not hold.

use cargo_cgp_undeclared_requirements::{
    required_impl_in_text, unmet_bound_in_text, unresolved_assoc_type_in_text,
};

// Property: `unresolved_assoc_type_in_text` returns the associated type and the trait of rustc's
//   `cannot find associated type` message and `None` for any other message (its doc).
#[test]
fn reads_the_names_an_unresolved_associated_type_message_names() {
    assert_eq!(
        unresolved_assoc_type_in_text("cannot find associated type `Eror` in trait `HasErrorType`"),
        Some(("Eror", "HasErrorType"))
    );
    assert_eq!(
        unresolved_assoc_type_in_text("cannot find type `Eror` in this scope"),
        None
    );
}

// Property: the bound of rustc's message on an unmet bound is read whole, also over every lifetime
//   and before a further clause, and that of any other message is none.
#[test]
fn reads_the_bound_that_does_not_hold() {
    for (text, expected) in [
        (
            "the trait bound `App: HasName` is not satisfied",
            Some("App: HasName"),
        ),
        (
            "the trait bound `for<'a> App: CanBorrow<'a>` is not satisfied in `Named<App>`",
            Some("for<'a> App: CanBorrow<'a>"),
        ),
        ("the trait bound `App: HasName`", None),
        ("required for `App` to implement `HasName`", None),
        ("", None),
    ] {
        assert_eq!(unmet_bound_in_text(text), expected, "{text}");
    }
}

// Property: the type and the trait of rustc's note on a bound behind another one are read whole,
//   and those of any other message are none.
#[test]
fn reads_the_impl_that_needs_the_bound() {
    for (text, expected) in [
        (
            "required for `Bag<App>` to implement `TagFor<u32>`",
            Some(("Bag<App>", "TagFor<u32>")),
        ),
        ("required for `App` to implement `HasName` here", None),
        ("required by a bound in `HasName`", None),
        ("the trait bound `App: HasName` is not satisfied", None),
    ] {
        assert_eq!(required_impl_in_text(text), expected, "{text}");
    }
}
