//! The rustc phrasing about an associated type that its trait does not declare.

use cargo_cgp_undeclared_requirements::unresolved_assoc_type_in_text;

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
