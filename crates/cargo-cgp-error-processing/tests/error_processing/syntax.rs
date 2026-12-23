//! Tests for reading text outside string literals, through the split of a spine cell.

use cargo_cgp_error_processing::scan_head_tail;

// Property: for all text, a `\"` inside a string literal does not end it, and a `\\` before a quote
// leaves that quote closing it.
#[test]
fn an_escape_decides_where_a_literal_ends() {
    assert_eq!(
        scan_head_tail(r#"Name<"a\\">, Nil>"#),
        Some((r#"Name<"a\\">"#, " Nil", 17))
    );
}

// Property: for all text whose last string literal does not close, the rest of the text is inside
// it, so nothing in it is read as code.
#[test]
fn an_unclosed_literal_runs_to_the_end() {
    assert_eq!(scan_head_tail(r#"u8, "Nil>"#), None);
}
