//! Tests for recognizing rustc's advice on an overflow.

use cargo_cgp_wiring_overflow::is_recursion_limit_help_text;

// Property: `is_recursion_limit_help_text` holds for rustc's recursion-limit advice and not for
//   another message (its doc).
#[test]
fn recognizes_the_recursion_limit_help() {
    assert!(is_recursion_limit_help_text(
        "consider increasing the recursion limit by adding a `#![recursion_limit = \"256\"]` attribute to your crate (`ui`)"
    ));
    assert!(!is_recursion_limit_help_text(
        "the trait `Foo` is not implemented for `Bar`"
    ));
}
