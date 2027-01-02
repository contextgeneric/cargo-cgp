//! `CanReadBorrowShape` on the compiler's context, over types that the compiler built.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_facts::CanReadBorrowShape as _;

use crate::rustc_borrow_shape::support::with_subject;

// Property: exactly the standard `String`, and an `Option` of it, have a form of their own.
#[test]
fn only_a_string_has_a_form_of_its_own() {
    let items = "pub mod own { pub struct String; }";
    for (ty, expected) in [
        ("String", BorrowShape::Str),
        ("Option<String>", BorrowShape::OptionStr),
        ("Option<Option<String>>", BorrowShape::Ref),
        ("Vec<String>", BorrowShape::Ref),
        ("&'static str", BorrowShape::Ref),
        ("own::String", BorrowShape::Ref),
        ("u8", BorrowShape::Ref),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(cx.borrow_shape(subject), expected, "borrowing `{ty}`");
        });
    }
}
