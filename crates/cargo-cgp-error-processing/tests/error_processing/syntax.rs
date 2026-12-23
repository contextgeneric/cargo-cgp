//! Tests for reading text outside string literals, through the three callers of its reader.

use cargo_cgp_error_processing::{render_variant, scan_head_tail, strip_module_paths};

// Property: for all text, a `\"` inside a string literal does not end it, and a `\\` before a quote
// leaves that quote closing it, for each reader of a literal.
#[test]
fn an_escape_decides_where_a_literal_ends() {
    assert_eq!(
        strip_module_paths(r#""a::B\"c::D" e::F"#).as_deref(),
        Some(r#""a::B\"c::D" F"#)
    );
    assert_eq!(
        strip_module_paths(r#""a::B\\" e::F"#).as_deref(),
        Some(r#""a::B\\" F"#)
    );
    assert_eq!(
        scan_head_tail(r#"Name<"a\\">, Nil>"#),
        Some((r#"Name<"a\\">"#, " Nil", 17))
    );
    assert_eq!(
        render_variant("V", Some(r#"Struct!(Symbol!("\")"))"#)),
        r#"V(Symbol!("\")"))"#
    );
}

// Property: for all text whose last string literal does not close, the rest of the text is inside
// it, so nothing in it is read as code.
#[test]
fn an_unclosed_literal_runs_to_the_end() {
    assert_eq!(strip_module_paths(r#""a::B"#), None);
    assert_eq!(scan_head_tail(r#"u8, "Nil>"#), None);
    // The `(` is inside the literal, so the call's own `)` still balances the body.
    assert_eq!(render_variant("V", Some(r#"Struct!("a(b)"#)), r#"V("a(b)"#);
}
