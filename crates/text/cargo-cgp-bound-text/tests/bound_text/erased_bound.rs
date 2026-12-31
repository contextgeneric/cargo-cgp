//! Tests for recognizing a bound of the compiler's in the text that the tool prints for it.

use cargo_cgp_bound_text::{has_object_lifetime, is_bound_of_erased};

// Property: the postcondition of `is_bound_of_erased`, for a lifetime in each place of a bound.
#[test]
fn a_bound_is_its_erased_text_with_lifetimes() {
    for (bound, erased) in [
        ("String: Shown", "String: Shown"),
        ("&'static u8: Shown", "&u8: Shown"),
        ("&'a mut u8: Shown", "&mut u8: Shown"),
        ("Wrap<'static, u8>: Shown", "Wrap<'_, u8>: Shown"),
        ("for<'x> Wrap<'x>: Shown", "Wrap<'_>: Shown"),
        ("for<'x, 'y> Two<'x, 'y>: Shown", "Two<'_, '_>: Shown"),
        ("for<'x> &'x u8: Shown", "&u8: Shown"),
        ("u8: ShownWith<'static>", "u8: ShownWith<'_>"),
        // The type binds this lifetime itself, so it is in both texts.
        ("for<'a> fn(&'a u8): Shown", "for<'a> fn(&'a u8): Shown"),
        (
            "Box<(dyn Fn(u8) -> u8 + 'static)>: Shown",
            "Box<dyn Fn(u8) -> u8>: Shown",
        ),
        ("&'static (dyn Send + 'static): Shown", "&dyn Send: Shown"),
        (
            "&'a (dyn Shown + Send + 'a): Shown",
            "&(dyn Shown + Send): Shown",
        ),
        (
            "(u8, (dyn Fn((u8, u8)) + 'static)): Shown",
            "(u8, dyn Fn((u8, u8))): Shown",
        ),
        // The quotes of a character make no lifetime.
        (
            "App: HasField<Symbol<1, Chars<'a', Nil>>, &'static u8>",
            "App: HasField<Symbol<1, Chars<'a', Nil>>, &u8>",
        ),
        // A trait can name itself by a path in its own message.
        ("Plain: serde::Serialize", "Plain: Serialize"),
        (
            "&'static Plain: serde::Deserialize<'de>",
            "&Plain: Deserialize<'_>",
        ),
    ] {
        assert!(is_bound_of_erased(bound, erased), "`{bound}` is `{erased}`");
    }
}

// Property: the postcondition of `is_bound_of_erased`, for two bounds that differ beyond lifetimes.
// Concern: the headline would then keep a bound that is not the cause, and the note would drop the
//   line with the cause.
// Handled: every other part is compared, and a path counts where both texts have one.
#[test]
fn a_bound_that_differs_beyond_lifetimes_is_another_one() {
    for (bound, erased) in [
        ("&'static u8: Shown", "&u16: Shown"),
        ("&'static mut u8: Shown", "&u8: Shown"),
        ("&'static u8: Shown", "u8: Shown"),
        ("Wrap<'static>: Shown", "Wrap<'_, '_>: Shown"),
        ("u8: ShownWith<'static>", "u8: Shown"),
        (
            "Box<(dyn Shown + Send + 'static)>: Shown",
            "Box<dyn Shown>: Shown",
        ),
        ("(u8,): Shown", "u8: Shown"),
        (
            "App: HasField<Chars<'a', Nil>>",
            "App: HasField<Chars<'b', Nil>>",
        ),
        ("String: one::Shown", "String: two::Shown"),
        ("one::Plain: Shown", "Plain: Shown"),
        ("String: Shown", "String: one::Shown"),
    ] {
        assert!(
            !is_bound_of_erased(bound, erased),
            "`{bound}` is not `{erased}`"
        );
    }
}

// Property: for all bounds, the object lifetime is one that the compiler adds in parentheses.
#[test]
fn an_object_lifetime_stands_in_a_trait_object_alone() {
    assert!(has_object_lifetime(
        "Box<(dyn Fn(u8) -> u8 + 'static)>: Shown"
    ));
    assert!(has_object_lifetime("&'a (dyn Shown + Send + 'a): Shown"));
    assert!(!has_object_lifetime(
        "Box<(dyn Shown + Send)>: ShownWith<'static>"
    ));
}
