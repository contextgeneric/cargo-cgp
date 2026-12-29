//! Tests for parsing rustc's trait-bound header.

use cargo_cgp_signals::{parse_trait_bound, unmet_bound_in_text};

// Property: for all trait-bound headers, `parse_trait_bound` gives the subject, the whole bound,
// the trait's last segment, and the raw generic arguments; any other message gives `None`.
#[test]
fn parses_a_trait_bound_header() {
    // What the headline of a failure takes from the parse: subject, whole bound, trait name.
    let parsed = parse_trait_bound(
        "the trait bound `Rectangle: CanUseComponent<AreaCalculatorComponent>` is not satisfied",
    )
    .expect("a trait-bound header must parse");
    assert_eq!(parsed.subject, "Rectangle");
    assert_eq!(
        parsed.bound,
        "Rectangle: CanUseComponent<AreaCalculatorComponent>"
    );
    assert_eq!(parsed.trait_name, "CanUseComponent");

    // A bound without generics parses too, with empty args.
    let parsed = parse_trait_bound("the trait bound `f64: std::cmp::Eq` is not satisfied")
        .expect("an ordinary bound must parse");
    assert_eq!(parsed.subject, "f64");
    assert_eq!(parsed.bound, "f64: std::cmp::Eq");
    assert_eq!(parsed.trait_name, "Eq");
    assert_eq!(parsed.args, "");

    assert!(parse_trait_bound("mismatched types").is_none());
}

// Property: the bound of rustc's message on an unmet bound is read whole, also over every lifetime
//   and before a further clause, and that of any other message is none.
#[test]
fn reads_the_bound_that_does_not_hold() {
    for (text, expected) in [
        (
            "the trait bound `App: HasName` is not satisfied",
            Some("App: HasName"),
        ),
        (
            "the trait bound `for<'a> App: CanBorrow<'a>` is not satisfied in `Named<App>`",
            Some("for<'a> App: CanBorrow<'a>"),
        ),
        ("the trait bound `App: HasName`", None),
        ("required for `App` to implement `HasName`", None),
        ("", None),
    ] {
        assert_eq!(unmet_bound_in_text(text), expected, "{text}");
    }
}
