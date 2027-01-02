//! The sentences and the codes of causes in a struct's field.

use cargo_cgp_fields::{FieldIssue, FieldTypeMismatch};

use super::support::{Leaf, cause_code, dependency_tree_leaf, field_leaf};

// Property: a missing field, an underived one, and one of the wrong type have the sentences and the
//   codes that the error-code catalog's `CGP-E110` to `CGP-E112` give them.
#[test]
fn a_field_has_the_sentence_and_the_code_of_its_issue() {
    assert_eq!(
        dependency_tree_leaf(&field_leaf("name", "App", FieldIssue::Missing)),
        "[CGP-E110] missing field `name` on `App`"
    );
    assert_eq!(
        dependency_tree_leaf(&field_leaf("name", "Person", FieldIssue::Present)),
        "[CGP-E111] `HasField` not derived for field `name` of `Person`"
    );
    let foreign = FieldIssue::Foreign {
        holder: "Vec<u8>".to_owned(),
    };
    assert_eq!(
        dependency_tree_leaf(&field_leaf("len", "App", foreign)),
        "[CGP-E110] the field `len` is not available on `Vec<u8>`, a type of another crate"
    );
    assert_eq!(
        dependency_tree_leaf(&Leaf::FieldTypeMismatch(FieldTypeMismatch {
            name: "height".to_owned(),
            owner: "Rectangle".to_owned(),
            expected: "f64".to_owned(),
            expected_normalized: None,
            actual: "i32".to_owned(),
        })),
        "[CGP-E112] field `height` on `Rectangle` has type `i32`, but `f64` is required"
    );
    assert_eq!(
        cause_code(&field_leaf("name", "App", FieldIssue::Missing)),
        "CGP-E110"
    );
}
