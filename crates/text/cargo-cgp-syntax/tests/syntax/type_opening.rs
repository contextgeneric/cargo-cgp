//! Tests for matching a type's name with its opening bracket.

use cargo_cgp_syntax::{NameStart, after_opening, find_opening, opening_len};

// Property: `find_opening` gives the first `name` that a `<` follows directly, and passes over one
// that something else follows.
#[test]
fn an_opening_is_a_name_with_its_bracket() {
    let text = "`Nil`, ConsList<u8>, Cons <u8>, Cons<u8, Nil>";
    for start in [NameStart::Anywhere, NameStart::Alone] {
        assert_eq!(find_opening(text, "Cons", start), Some(32), "{start:?}");
        assert_eq!(find_opening(text, "Nil", start), None, "{start:?}");
    }
}

// Property: `NameStart::Alone` passes over a name that ends a longer one, and `NameStart::Anywhere`
// takes it.
#[test]
fn a_name_alone_is_not_the_end_of_a_longer_one() {
    for longer in ["PathCons<", "_Cons<", "éCons<", "2Cons<"] {
        let text = format!("{longer}u8>, &Cons<u8>");
        let end = longer.len() - "Cons<".len();
        assert_eq!(find_opening(&text, "Cons", NameStart::Anywhere), Some(end));
        let alone = text.len() - "Cons<u8>".len();
        assert_eq!(find_opening(&text, "Cons", NameStart::Alone), Some(alone));
    }
    assert_eq!(find_opening("Cons<u8>", "Cons", NameStart::Alone), Some(0));
}

// Concern: a search that steps over whole matches of the name misses one that overlaps the match
// before it.
// Handled: `find_opening` looks at each `<`, and reads the name that ends there.
#[test]
fn a_name_that_overlaps_itself_is_found() {
    assert_eq!(find_opening("AAA<u8>", "AA", NameStart::Anywhere), Some(1));
}

// Property: for all `text` starting with `name` and a `<`, `after_opening` gives the rest, which
// starts `opening_len(name)` bytes in, and `None` for any other text.
#[test]
fn the_text_after_an_opening_starts_past_its_bracket() {
    let text = "Cons<u8, Nil>";
    assert_eq!(after_opening(text, "Cons"), Some("u8, Nil>"));
    assert_eq!(&text[opening_len("Cons")..], "u8, Nil>");
    assert_eq!(after_opening("ConsList<u8>", "Cons"), None);
    assert_eq!(after_opening("PathCons<u8, Nil>", "Cons"), None);
}
