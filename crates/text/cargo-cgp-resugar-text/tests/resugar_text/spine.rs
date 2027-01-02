//! Tests for the split of a spine cell into its head and tail.

use cargo_cgp_resugar_text::scan_head_tail;

// Property: for all text after a cell's opening token, `scan_head_tail` splits at the first
// top-level comma and ends just past the matching `>`, whatever nesting and string literals hold,
// and gives `None` when either is missing.
#[test]
fn scan_head_tail_splits_at_the_top_level_comma() {
    // The scan reads the text after a cell's opening token; nesting and string literals hide their
    // commas and closing brackets, and the offset points just past the cell's own `>`.
    let after = "Symbol<3, Chars<'a', Nil>>, Cons<(u8, u16), Nil>> rest";
    let (head, tail, end) = scan_head_tail(after).unwrap();
    assert_eq!(head, "Symbol<3, Chars<'a', Nil>>");
    assert_eq!(tail, " Cons<(u8, u16), Nil>");
    assert_eq!(&after[end..], " rest");

    let (head, tail, _) = scan_head_tail(r#"Name<"a, >b">, Nil>"#).unwrap();
    assert_eq!((head, tail), (r#"Name<"a, >b">"#, " Nil"));

    // An escaped quote does not end the string literal.
    let (head, tail, _) = scan_head_tail(r#"Name<"a\", >b">, Nil>"#).unwrap();
    assert_eq!((head, tail), (r#"Name<"a\", >b">"#, " Nil"));

    // No top-level comma, or no matching close, declines.
    assert_eq!(scan_head_tail("Nil>"), None);
    assert_eq!(scan_head_tail("u8, Nil"), None);
}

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

// Property: for all elements that hold a function type, its arrow closes no bracket, whether the
// type is the element, stands inside another one, or gives back a type with brackets.
#[test]
fn an_arrow_closes_no_bracket() {
    for head in [
        "fn(u8) -> u8",
        "fn(u8) -> Vec<u8>",
        "Box<dyn Fn(u8, u16) -> u8>",
        "fn(fn(u8) -> u8) -> fn() -> u8",
    ] {
        let text = format!("{head}, Nil> rest");
        assert_eq!(
            scan_head_tail(&text),
            Some((head, " Nil", head.len() + ", Nil>".len())),
        );
    }
}
