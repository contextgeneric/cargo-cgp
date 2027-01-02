//! Tests for the borrowed form of a type.

use cargo_cgp_borrow_shape::{BorrowShape, borrowed_type};

// Property: the postcondition of borrowed_type, one case per shape.
#[test]
fn a_borrow_takes_the_form_of_its_field_type() {
    assert_eq!(borrowed_type(BorrowShape::Str, "String"), "&str");
    assert_eq!(
        borrowed_type(BorrowShape::OptionStr, "Option<String>"),
        "Option<&str>"
    );
    assert_eq!(borrowed_type(BorrowShape::Ref, "Config"), "&Config");
}
