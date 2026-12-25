//! Tests for the subjects read out of rustc's messages.

use cargo_cgp_signals::{
    names_component, overflow_requirement_in_text, required_trait_name, unresolved_type_in_text,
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
