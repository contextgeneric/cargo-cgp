//! The rustc phrasings about a name that does not resolve.

use cargo_cgp_wiring_names::{
    is_missing_generics_text, is_missing_type_parameter_help_text, is_statement_guard_text,
    is_unmarked_provider_text, unresolved_module_type_in_text,
};

// Property: `is_missing_type_parameter_help_text` holds for that suggestion and not for rustc's
//   other help on an unresolved name (its doc).
#[test]
fn the_missing_type_parameter_signal_matches_only_that_help() {
    assert!(is_missing_type_parameter_help_text(
        "you might be missing a type parameter"
    ));
    assert!(!is_missing_type_parameter_help_text(
        "a struct with a similar name exists"
    ));
    assert!(!is_missing_type_parameter_help_text(
        "consider importing this struct"
    ));
}

// Property: `unresolved_module_type_in_text` returns the type and the module of rustc's
//   `cannot find type … in module …` message, the form a qualified path gets, and of the one that
//   names a crate for its root module, and nothing for the in-scope form.
#[test]
fn reads_the_type_and_the_module_of_the_qualified_form() {
    assert_eq!(
        unresolved_module_type_in_text(
            "cannot find type `GreeterComponent` in module `crate::facade`"
        ),
        Some(("GreeterComponent", "crate::facade")),
    );
    assert_eq!(
        unresolved_module_type_in_text("cannot find type `GreeterComponent` in crate `shop`"),
        Some(("GreeterComponent", "shop")),
    );
    assert_eq!(
        unresolved_module_type_in_text("cannot find type `GreeterComponent` in this scope"),
        None,
    );
}

// Property: `is_missing_generics_text` holds for rustc's message on the struct of the name alone,
//   and not for another struct, for a trait, or for arguments of a wrong number.
#[test]
fn the_missing_generics_signal_matches_only_that_struct() {
    let matches = |text| is_missing_generics_text(text, "GreeterComponent");
    assert!(matches("missing generics for struct `GreeterComponent`"));
    for other in [
        "missing generics for struct `ReaderComponent`",
        "missing generics for struct `shop::GreeterComponent`",
        "missing generics for trait `GreeterComponent`",
        "struct takes 1 generic argument but 0 generic arguments were supplied",
    ] {
        assert!(!matches(other), "{other}");
    }
}

// Property: `is_unmarked_provider_text` holds for rustc's message on an unmet `IsProviderFor` bound
//   of any type, and not for one on another trait whose text names it.
#[test]
fn the_unmarked_provider_signal_matches_only_that_bound() {
    for text in [
        "the trait bound `GreetHello: IsProviderFor<GreeterComponent, __Context__>` is not satisfied",
        "the trait bound `shop::Greet<u8>: IsProviderFor<shop::Key<u8>, App, u8>` is not satisfied",
    ] {
        assert!(is_unmarked_provider_text(text), "{text}");
    }
    for text in [
        "the trait bound `App: CanUseComponent<GreeterComponent>` is not satisfied",
        "the trait bound `App: Holds<dyn IsProviderFor<K, C, P>>` is not satisfied",
        "conflicting implementations of trait `IsProviderFor<GreeterComponent, _>` for type `App`",
    ] {
        assert!(!is_unmarked_provider_text(text), "{text}");
    }
}

// Property: `is_statement_guard_text` holds for the message that CGP gives the bound of a `type`
//   statement, on any type, and not for one that quotes more, or that names the trait of the bound.
#[test]
fn the_statement_guard_signal_matches_only_that_message() {
    for text in [
        "`std::fmt::Error` is not the key of an abstract type",
        "`Slot<T>` is not the key of an abstract type",
    ] {
        assert!(is_statement_guard_text(text), "{text}");
    }
    for text in [
        "the trait bound `Label: IsTypeComponent` is not satisfied",
        "[CGP-E063] `Label` is not the key of an abstract type, but a `type` statement binds one",
        "Label is not the key of an abstract type",
        " is not the key of an abstract type",
    ] {
        assert!(!is_statement_guard_text(text), "{text}");
    }
}
