//! Tests for telling a key that can be pasted as an entry from one that cannot.

use cargo_cgp_wiring_key::is_typeable_key;

// Property: a key is typeable exactly when the compiler erased no lifetime in it, so it holds
//   neither a reference nor a `'_` (`is_typeable_key`'s doc).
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

// Concern: the character `'_'` of a `Symbol!` spelled out could read as an erased lifetime.
// Handled: a quote after the underscore closes a character, and each place in the key is checked.
#[test]
fn an_underscore_character_is_no_lifetime() {
    assert!(is_typeable_key("Symbol<1, Chars<'_', Nil>>"));
    assert!(!is_typeable_key("Wrap<Symbol<1, Chars<'_', Nil>>, '_>"));
}
