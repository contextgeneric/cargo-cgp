//! Tests for the comparison of a bound with one over every lifetime, over the compiler's texts.

use cargo_cgp_undeclared_requirements::is_instance_over_lifetimes;

// Property: the postcondition of `is_instance_over_lifetimes`.
// Concern: an error on a bound that the declaration leaves would be dropped, and nothing else would
//   name its cause.
// Handled: a lifetime of the binder stands for one lifetime alone, and every other part is
//   compared.
#[test]
fn a_bound_is_an_instance_by_the_lifetimes_of_the_binder_alone() {
    let every = "for<'b> C: Borrow<'b>";
    let twice = "for<'b> C: Pair<'b, 'b>";
    let two = "for<'x, 'y> C: Pair<'x, 'y>";
    let beside = "for<'b> C: Pair<'b, 'text>";
    for (bound, declared, expected) in [
        (every, every, true),
        ("for<'c> C: Borrow<'c>", every, true),
        ("C: Borrow<'static>", every, true),
        ("C: Borrow<'_>", every, true),
        ("C: Lend<'b>", every, false),
        ("D: Borrow<'b>", every, false),
        ("C: Borrow", every, false),
        ("C: Pair<'a, 'a>", twice, true),
        ("C: Pair<'a, 'c>", twice, false),
        ("C: Pair<'_, '_>", twice, false),
        (two, twice, false),
        (twice, two, true),
        ("for<'c> C: Pair<'c, 'static>", two, true),
        ("C: Pair<'static, 'text>", beside, true),
        ("C: Pair<'text, 'static>", beside, false),
        (every, "C: Borrow<'static>", false),
        ("C: Borrow<'static>", "C: Borrow<'static>", true),
        ("C: Tag<&'static u8>", "for<'b> C: Tag<&'b u8>", true),
        ("C: Tag<&'static u16>", "for<'b> C: Tag<&'b u8>", false),
        ("C: Tag<&'static mut u8>", "for<'b> C: Tag<&'b u8>", false),
        ("C: Tag<&u8>", "for<'b> C: Tag<&'b u8>", true),
        ("C: Tag<&mut u8>", "for<'b> C: Tag<&'b mut u8>", true),
        ("C: Tag<&mut u8>", "for<'b> C: Tag<&'b u8>", false),
        (
            "C: Tag<(&u8, &u8)>",
            "for<'b> C: Tag<(&'b u8, &'b u8)>",
            false,
        ),
        ("C: Tag<&u8>", "C: Tag<&'static u8>", false),
        ("C: Tag<&u8>", "C: Tag<&u8>", true),
        ("Borrow<'static>", "for<'b> Borrow<'b>", true),
        ("C: HasName", "C: HasName", true),
    ] {
        let found = is_instance_over_lifetimes(bound, declared);
        assert_eq!(found, expected, "`{bound}` of `{declared}`");
    }
}

// Property: a lifetime that the declaration names on its own stands for that one alone, and not for
//   every lifetime, whatever name the bound gives those.
// Concern: a provider can call its own lifetime as the bound of a type calls every one.
// Handled: a lifetime that the bound ranges over matches one of the declaration's binder alone.
#[test]
fn a_lifetime_of_the_provider_does_not_stand_for_every_one() {
    for (bound, declared, expected) in [
        ("for<'c> C: Borrow<'c>", "C: Borrow<'c>", false),
        ("C: Borrow<'c>", "C: Borrow<'c>", true),
        (
            "for<'c> C: Pair<'static, 'c>",
            "for<'b> C: Pair<'b, 'c>",
            false,
        ),
        ("for<'d> C: Pair<'d, 'c>", "for<'b> C: Pair<'b, 'c>", true),
        (
            "for<'c> C: Pair<'c, 'text>",
            "for<'b> C: Pair<'b, 'text>",
            true,
        ),
    ] {
        let found = is_instance_over_lifetimes(bound, declared);
        assert_eq!(found, expected, "`{bound}` of `{declared}`");
    }
}

// Property: a character of a field's name is no lifetime, so it is compared as it is.
// Concern: the compiler writes a name as `Chars<'b', …>`, in the quotes of a lifetime's start.
// Handled: a character ends with a quote too.
#[test]
fn a_character_is_no_lifetime() {
    let declared = "for<'b> C: Has<Chars<'b', Chars<'_', Nil>>, 'b>";
    for (bound, expected) in [
        ("C: Has<Chars<'b', Chars<'_', Nil>>, 'static>", true),
        ("C: Has<Chars<'c', Chars<'_', Nil>>, 'static>", false),
        ("C: Has<Chars<'b', Chars<' ', Nil>>, 'static>", false),
    ] {
        let found = is_instance_over_lifetimes(bound, declared);
        assert_eq!(found, expected, "{bound}");
    }
}

// Property: a lifetime that a type in the bound binds itself is no lifetime that the declaration
//   gives, while another one beside it is.
// Concern: `for<'a> fn(&'a u8, &'a u8)` reads like the requirement with `'a` in place of `'b`.
// Handled: no lifetime of the binder stands for one that a type in the bound binds.
#[test]
fn a_lifetime_bound_inside_stands_for_none_of_the_binder() {
    let declared = "for<'b> C: Tag<for<'a> fn(&'b u8, &'a u8)>";
    for (bound, expected) in [
        ("C: Tag<for<'a> fn(&'static u8, &'a u8)>", true),
        ("for<'c> C: Tag<for<'a> fn(&'c u8, &'a u8)>", true),
        ("C: Tag<for<'a> fn(&'a u8, &'a u8)>", false),
        (declared, true),
    ] {
        let found = is_instance_over_lifetimes(bound, declared);
        assert_eq!(found, expected, "{bound}");
    }
}
