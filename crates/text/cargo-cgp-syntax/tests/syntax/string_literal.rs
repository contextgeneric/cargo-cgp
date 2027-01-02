//! Tests for telling a string literal from the code around it.

use cargo_cgp_syntax::{code_chars, string_literal_end};

// Property: for all text and `open` at a `"`, `string_literal_end` is just past the first unescaped
// quote after `open`, or the end of the text.
#[test]
fn a_literal_ends_just_past_its_closing_quote() {
    assert_eq!(string_literal_end(r#"x"ab"y"#, 1), 5);
    assert_eq!(string_literal_end(r#""é"y"#, 0), 4);
    assert_eq!(string_literal_end(r#""a\"b"y"#, 0), 6);
    assert_eq!(string_literal_end(r#""a"#, 0), 2);
    assert_eq!(string_literal_end(r#"""#, 0), 1);
}

// Property: for all text, `code_chars` gives exactly the characters outside string literals, each
// with its own byte offset.
#[test]
fn code_chars_leaves_out_literals_and_their_quotes() {
    let found: Vec<(usize, char)> = code_chars(r#"é"a"b"c"#).collect();
    assert_eq!(found, [(0, 'é'), (5, 'b')]);
}
