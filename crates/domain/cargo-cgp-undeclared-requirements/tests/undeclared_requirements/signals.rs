//! The rustc phrasings about an associated type that its trait does not declare, about a bound on
//! the generated context, about a bound that fails since another one does, and about a type that is
//! not well-formed.

use cargo_cgp_undeclared_requirements::{
    ill_formed_type_in_text, names_context_bound_text, names_ill_formed_context_type_text,
    required_impl_in_text, unresolved_assoc_type_in_text,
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

// Property: a message counts exactly when it quotes a bound on the generated context itself,
//   whether or not the bound is over every lifetime.
// Concern: a `for<'b>` stands before the type, so a search for the type at the start of the quote
//   misses the bound, and a search for it anywhere takes a bound on a type that holds the context.
// Handled: the binder is taken off first, and the rest has to start with the context.
#[test]
fn a_bound_on_the_context_counts_with_and_without_a_binder() {
    let unmet = |bound: &str| format!("the trait bound `{bound}` is not satisfied");
    for (bound, expected) in [
        ("__Context__: HasName", true),
        ("for<'b> __Context__: CanBorrow<'b>", true),
        ("for<'x, 'y> __Context__: CanPair<'x, 'y, &'x u8>", true),
        ("for<'b> &'b __Context__: CanBorrow<'b>", false),
        ("Option<__Context__>: HasName", false),
        ("for<'b> Item: TagFor<&'b __Context__>", false),
        ("App: for<'b> TagFor<&'b __Context__>", false),
        ("__Context__Kind: HasName", false),
        ("Context: HasName", false),
    ] {
        let text = unmet(bound);
        assert_eq!(names_context_bound_text(&text), expected, "{text}");
        let within = format!("{text} in `Named<App>`");
        assert_eq!(names_context_bound_text(&within), expected, "{within}");
    }
    let outside = "the bound of `HasName` on __Context__: HasName";
    assert!(!names_context_bound_text(outside));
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

// Property: the type of rustc's two texts on one that is not well-formed is read whole, and that of
//   any other text is none. Only a type with the generated context in it counts as the context's.
#[test]
fn reads_the_type_that_is_not_well_formed() {
    for (text, expected, of_context) in [
        (
            "the type `Option<<__Context__ as HasErrorType>::Error>` is not well-formed",
            Some("Option<<__Context__ as HasErrorType>::Error>"),
            true,
        ),
        (
            "impl has extra requirement `Vec<<__Context__ as HasErrorType>::Error> well-formed`",
            Some("Vec<<__Context__ as HasErrorType>::Error>"),
            true,
        ),
        (
            "the type `Named<App>` is not well-formed",
            Some("Named<App>"),
            false,
        ),
        (
            "impl has extra requirement `__Context__: HasName`",
            None,
            false,
        ),
        ("the type `__Context__` is fine", None, false),
        ("", None, false),
    ] {
        assert_eq!(ill_formed_type_in_text(text), expected, "{text}");
        assert_eq!(
            names_ill_formed_context_type_text(text),
            of_context,
            "{text}"
        );
    }
}
