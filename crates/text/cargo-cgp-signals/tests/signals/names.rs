//! Tests for the subjects read out of rustc's messages.

use cargo_cgp_signals::{
    behind_pointers, candidate_trait_in_text, conflicting_trait_in_text, conflicting_type_in_text,
    names_component, overflow_requirement_in_text, required_trait_name, unmet_bound_in_text,
    unresolved_type_in_text,
};

// Property: `overflow_requirement_in_text` returns the text after rustc's overflow lead, the
//   requirement with its closing backtick, and `None` for any other message (its doc).
#[test]
fn reads_the_rest_of_an_overflow_message() {
    assert_eq!(
        overflow_requirement_in_text("overflow evaluating the requirement `Person: CanGreet`"),
        Some("Person: CanGreet`")
    );
    assert_eq!(overflow_requirement_in_text("mismatched types"), None);
}

// Property: for all contexts `C`, module paths `m`, traits `T`, and arguments `A`, the trait of
//   `C: m::T<A>` is `T`, and a requirement without a bound has none (`required_trait_name`'s doc).
#[test]
fn reads_the_trait_of_an_overflowing_requirement() {
    for (requirement, name) in [
        ("Person: CanGreet", Some("CanGreet")),
        ("Person: greeting::CanGreet", Some("CanGreet")),
        ("App: CanShow<u32>", Some("CanShow")),
        // The paths of the context and of an argument are not the trait's.
        (
            "app::App: greeting::CanShow<shapes::Rectangle>",
            Some("CanShow"),
        ),
        ("<App as HasScalarType>::Scalar", None),
    ] {
        assert_eq!(required_trait_name(requirement), name, "{requirement}");
    }
}

// Property: `unresolved_type_in_text` returns the name of rustc's `cannot find type` message and
//   `None` for another kind of item or another message (its doc).
#[test]
fn reads_the_name_an_unresolved_type_message_names() {
    assert_eq!(
        unresolved_type_in_text("cannot find type `Error` in this scope"),
        Some("Error")
    );
    assert_eq!(
        unresolved_type_in_text("cannot find trait `Error` in this scope"),
        None
    );
    assert_eq!(
        unresolved_type_in_text("cannot find type `Error` in module `app`"),
        None
    );
}

// Property: `conflicting_trait_in_text` and `conflicting_type_in_text` return the two names of
//   rustc's `E0119` whole, and `None` for a message without that name (their docs).
// Concern: an argument of the trait can hold the words between the two names.
// Handled: the words count only with their backticks, which no type holds.
#[test]
fn reads_the_trait_and_the_type_of_a_conflict() {
    for (message, conflicting_trait, conflicting_type) in [
        (
            "conflicting implementations of trait `__CheckApp<ShowerComponent, u8>` for type `App`",
            Some("__CheckApp<ShowerComponent, u8>"),
            Some("App"),
        ),
        (
            "conflicting implementations of trait `a::CheckApp<&'static str, ()>` for type `a::App<_>`",
            Some("a::CheckApp<&'static str, ()>"),
            Some("a::App<_>"),
        ),
        (
            "conflicting implementations of trait `Named<Symbol!(\"x for type y\")>` for type `&App`",
            Some("Named<Symbol!(\"x for type y\")>"),
            Some("&App"),
        ),
        (
            "conflicting implementations of trait `Merged<_>`",
            Some("Merged<_>"),
            None,
        ),
        (
            "the trait `CanShow` is not implemented for type `App`",
            None,
            None,
        ),
        ("mismatched types", None, None),
    ] {
        assert_eq!(
            conflicting_trait_in_text(message),
            conflicting_trait,
            "{message}"
        );
        assert_eq!(
            conflicting_type_in_text(message),
            conflicting_type,
            "{message}"
        );
    }
}

/// The `E0277` that rustc reports on a `#[check_providers]` entry for the component `named`.
fn provider_check_message(named: &str) -> String {
    format!("the trait bound `GreetHello: IsProviderFor<{named}, App>` is not satisfied")
}

// Property: a message names a marker exactly when an `IsProviderFor` bound holds the marker's path
//   or the last segments of it, whatever follows the name in the bound (`names_component`'s doc).
#[test]
fn a_bound_names_its_component_by_any_ending_of_its_path() {
    let marker = "app::greeting::GreeterComponent";
    for (named, expected) in [
        ("GreeterComponent", true),
        ("greeting::GreeterComponent", true),
        ("app::greeting::GreeterComponent", true),
        ("FarewellComponent", false),
        ("legacy::GreeterComponent", false),
        // A name that extends the marker's, or that the marker's extends, is another component.
        ("GreeterComponentV2", false),
        ("Component", false),
    ] {
        let message = provider_check_message(named);
        assert_eq!(names_component(&message, marker), expected, "{message}");
    }
    assert!(names_component(
        &provider_check_message("GreeterComponent"),
        "GreeterComponent"
    ));
    // The name ends at the bracket that closes the bound, or that opens the component's arguments.
    assert!(names_component("`IsProviderFor<GreeterComponent>`", marker));
    assert!(names_component(
        "`IsProviderFor<GreeterComponent<u32>, App>`",
        marker
    ));
}

// Property: every `IsProviderFor` bound of a message counts, and a component named outside of one
//   does not (`names_component`'s doc).
#[test]
fn only_the_bounds_of_a_message_name_a_component() {
    let two =
        "`IsProviderFor<FarewellComponent, App>` requires `IsProviderFor<GreeterComponent, App>`";
    assert!(names_component(two, "GreeterComponent"));
    assert!(names_component(two, "FarewellComponent"));
    let outside = "`GreeterComponent` is not `IsProviderFor<FarewellComponent, App>`";
    assert!(!names_component(outside, "GreeterComponent"));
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

// Property: every reference goes, with its lifetime and its `mut`, and every standard pointer
//   around the whole type, in any order and at any depth. Nothing else goes (the doc of
//   `behind_pointers`).
// Concern: a type that only holds a pointer, or whose name ends like one, is no pointer itself.
// Handled: only a pointer that the type starts with is taken off.
#[test]
fn a_type_is_read_behind_its_pointers() {
    let types = [
        "App",
        "Option<&'a App>",
        "Vec<Box<App>>",
        "MyBox<App>",
        "dyn Fn(&App) -> Box<u8>",
        "mutable",
        "[u8]",
    ];
    let pointers = [
        ("&", ""),
        ("&mut ", ""),
        ("&'a ", ""),
        ("&'static mut ", ""),
        ("&'_ ", ""),
        ("Box<", ">"),
        ("Rc<", ">"),
        ("Arc<", ">"),
        ("Pin<", ">"),
    ];
    for ty in types {
        assert_eq!(behind_pointers(ty), ty);
        for (open, close) in pointers {
            let once = format!("{open}{ty}{close}");
            assert_eq!(behind_pointers(&once), ty, "{once}");
            for (open, close) in pointers {
                let twice = format!("{open}{once}{close}");
                assert_eq!(behind_pointers(&twice), ty, "{twice}");
            }
        }
    }
}

// Property: `candidate_trait_in_text` gives the path of the trait as printed, and nothing for a
//   candidate of an impl or one of several (its doc).
#[test]
fn reads_the_trait_of_the_one_candidate() {
    for (text, expected) in [
        (
            "the candidate is defined in the trait `Greeter`",
            Some("Greeter"),
        ),
        (
            "the candidate is defined in the trait `shop::Greeter`",
            Some("shop::Greeter"),
        ),
        ("candidate #1 is defined in the trait `Greeter`", None),
        (
            "the candidate is defined in an impl for the type `App`",
            None,
        ),
    ] {
        assert_eq!(candidate_trait_in_text(text), expected, "{text}");
    }
}
