//! Tests for the `and`-joined list.

use cargo_cgp_phrase::quoted_list;

// Property: `quoted_list` joins names with the Oxford comma.
#[test]
fn names_are_joined_with_the_oxford_comma() {
    assert_eq!(quoted_list(&[]), "");
    assert_eq!(quoted_list(&["a".to_owned()]), "`a`");
    assert_eq!(
        quoted_list(&["a".to_owned(), "b".to_owned()]),
        "`a` and `b`"
    );
    assert_eq!(
        quoted_list(&["a".to_owned(), "b".to_owned(), "c".to_owned()]),
        "`a`, `b`, and `c`"
    );
}
