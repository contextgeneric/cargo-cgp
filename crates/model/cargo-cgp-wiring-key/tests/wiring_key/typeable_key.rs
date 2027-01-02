//! Tests for telling a key that can be pasted as an entry from one that cannot.

use cargo_cgp_wiring_key::is_typeable_key;

// Property: a key is not typeable when the compiler erased a lifetime in it, so that it holds a
//   reference or a `'_` (`is_typeable_key`'s doc).
#[test]
fn a_key_with_an_erased_lifetime_is_not_typeable() {
    for key in [
        "GreeterComponent",
        "Vec<u64>",
        "@app.GreeterComponent.String",
    ] {
        assert!(is_typeable_key(key), "{key}");
    }
    for key in [
        "&u64",
        "@ItemEncoderComponent.&u64",
        "Wrap<'_>",
        "Wrap<'_, u64>",
    ] {
        assert!(!is_typeable_key(key), "{key}");
    }
}

// Property: an array or a slice that is the whole key, or a whole segment of a path, is not
//   typeable, since the macros read its brackets as a list. One inside another type is.
#[test]
fn a_key_that_reads_as_a_list_is_not_typeable() {
    for key in ["[u8; 2]", "[u8]", "@Label.[u8; 2]", "@Label.[u8; 2].u64"] {
        assert!(!is_typeable_key(key), "{key}");
    }
    for key in [
        "Vec<[u8; 2]>",
        "@Label.Vec<[u8; 2]>",
        "@Label.(u8, [u8; 2])",
    ] {
        assert!(is_typeable_key(key), "{key}");
    }
}

// Concern: the character `'_'` of a `Symbol!` spelled out could read as an erased lifetime.
// Handled: a quote after the underscore closes a character, and each place in the key is checked.
#[test]
fn an_underscore_character_is_no_lifetime() {
    assert!(is_typeable_key("Symbol<1, Chars<'_', Nil>>"));
    assert!(!is_typeable_key("Wrap<Symbol<1, Chars<'_', Nil>>, '_>"));
}
