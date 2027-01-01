//! Tests for the subjects read out of rustc's messages.

use cargo_cgp_signals::{
    behind_pointers, candidate_trait_in_text, conflicting_trait_in_text, conflicting_type_in_text,
    names_component, overflow_requirement_in_text, required_trait, required_trait_name,
    required_trait_path, required_type, subject_and_trait, unresolved_type_in_text,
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
//   `C: m::T<A>` is `T` with the path `m::T`, and a requirement without a bound has neither (the
//   docs of `required_trait_name` and `required_trait_path`).
#[test]
fn reads_the_trait_of_an_overflowing_requirement() {
    for (requirement, name, path) in [
        ("Person: CanGreet", Some("CanGreet"), Some("CanGreet")),
        (
            "Person: greeting::CanGreet",
            Some("CanGreet"),
            Some("greeting::CanGreet"),
        ),
        ("App: CanShow<u32>", Some("CanShow"), Some("CanShow")),
        // The paths of the context and of an argument are not the trait's.
        (
            "app::App: greeting::CanShow<shapes::Rectangle>",
            Some("CanShow"),
            Some("greeting::CanShow"),
        ),
        ("<App as HasScalarType>::Scalar", None, None),
    ] {
        assert_eq!(required_trait_name(requirement), name, "{requirement}");
        assert_eq!(required_trait_path(requirement), path, "{requirement}");
    }
}

// Property: for all types `C` and traits `T`, the two sides of `C: T` are `C` and `T`, whole, and a
//   requirement without a bound has neither (the docs of `required_type` and `required_trait`).
#[test]
fn reads_both_sides_of_an_overflowing_requirement() {
    for (subject, trait_ref) in [
        ("App", "CanGreet"),
        ("app::App", "greeting::CanShow<u8>"),
        ("shop::Shop<app::App>", "CanGreet"),
    ] {
        let requirement = format!("{subject}: {trait_ref}");
        assert_eq!(required_type(&requirement), Some(subject), "{requirement}");
        assert_eq!(
            required_trait(&requirement),
            Some(trait_ref),
            "{requirement}"
        );
    }
    let projection = "<App as HasScalarType>::Scalar == _";
    assert_eq!(required_type(projection), None);
    assert_eq!(required_trait(projection), None);
}

// Property: for all types `C` and paths `T` of a trait without arguments, both `C: T` and
//   `<C as T>::N == X` give `C` and `T`, whatever `X` is (the doc of `subject_and_trait`).
// Concern: an argument of the type can hold the separators of both forms.
// Handled: of each separator, the last one counts that stands before the end of the trait.
#[test]
fn reads_the_type_and_the_trait_of_both_forms() {
    for (subject, trait_path) in [
        ("App", "CanGreet"),
        ("app::App", "greeting::CanGreet"),
        ("main::App", "main::{closure#0}::CanGreet"),
        ("Shop<u8>", "CanGreet"),
        ("View<'_>", "CanGreet"),
        ("Tagged<\"a: b\">", "CanGreet"),
        (
            "Shop<<App as HasErrorType>::Error>",
            "cgp::prelude::HasErrorType",
        ),
    ] {
        let expected = Some((subject, trait_path));
        let bound = format!("{subject}: {trait_path}");
        assert_eq!(subject_and_trait(&bound), expected, "{bound}");
        for term in ["_", "String", "<Shop<u8> as HasOther>::Other"] {
            let projection = format!("<{subject} as {trait_path}>::Error == {term}");
            assert_eq!(subject_and_trait(&projection), expected, "{projection}");
        }
    }
}

// Property: a trait with arguments gives nothing in either form, and neither does a text of another
//   form (the doc of `subject_and_trait`).
#[test]
fn reads_no_trait_with_arguments() {
    for text in [
        "App: CanShow<u8>",
        "App: CanShow<\"a: b\">",
        "<App as HasItem<u8>>::Item == _",
        "<App as HasErrorType>::Error",
        "u8 == _",
        "App",
        "",
    ] {
        assert_eq!(subject_and_trait(text), None, "{text}");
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
