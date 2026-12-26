//! The phrasings that the stages read.

use cargo_cgp_module_types::compared_types_in_text;

// Property: the two types of an `E0308`'s note are read, the expected one first, whatever kind each
//   line names and however it is indented. Any other text has none.
#[test]
fn the_types_of_a_mismatch_are_read_off_its_note() {
    for (text, types) in [
        (
            "expected associated type `<C as T>::Label`\n              found enum `__Label<u8>`",
            Some(("<C as T>::Label", "__Label<u8>")),
        ),
        (
            "        expected enum `Option<_>`\nfound associated type `<C as T>::Label` (`a::B`)",
            Some(("Option<_>", "<C as T>::Label")),
        ),
        ("expected `u8`\n   found `u16`", Some(("u8", "u16"))),
        ("expected `u8`, found `u16`", None),
        ("expected `u8`\nbecause of `u16`", None),
        ("required by `u8`\nfound `u16`", None),
        ("expected type `u8\nfound type `u16`", None),
        ("method defined here", None),
    ] {
        assert_eq!(compared_types_in_text(text), types, "{text}");
    }
}
