//! Tests for the rule CGP macros follow for the names they invent.

use cargo_cgp_error_processing::{
    dispatch_walk_name, elide_generated_lifetimes, is_reserved_name, reserved_names,
};

// Property: `is_reserved_name` holds exactly for two underscores at each end of a non-empty name
// that neither starts nor ends with an underscore of its own.
#[test]
fn a_reserved_name_has_two_underscores_at_each_end() {
    assert!(is_reserved_name("__Context__"));
    assert!(is_reserved_name("__a0__"));
    assert!(is_reserved_name("__compute_area__"));
    // A name the program wrote: a pair at one end only, a pair inside, a third underscore at an
    // end, or underscores alone.
    assert!(!is_reserved_name("__init"));
    assert!(!is_reserved_name("snake__case"));
    assert!(!is_reserved_name("___Context__"));
    assert!(!is_reserved_name("__Context___"));
    assert!(!is_reserved_name("____"));
    assert!(!is_reserved_name("Context"));
}

// Property: `reserved_names` gives exactly the words of `text` that `is_reserved_name` accepts,
// without a lifetime's quote.
#[test]
fn reserved_names_are_the_double_underscore_words() {
    // A generated lifetime, without its quote, and a generated type parameter.
    assert_eq!(reserved_names("Cow<'__a__, str>"), vec!["__a__"]);
    assert_eq!(
        reserved_names("'__a0__ and `__Context__`"),
        vec!["__a0__", "__Context__"]
    );
    assert_eq!(
        reserved_names("__compute_area__()"),
        vec!["__compute_area__"]
    );
    // A name with underscores only inside, a leading pair alone, a word that merely contains a
    // pair or ends in one, a triple underscore, uneven ends, and underscores alone are not
    // reserved names.
    assert!(reserved_names("snake_case_name").is_empty());
    assert!(reserved_names("__private").is_empty());
    assert!(reserved_names("my__a__b").is_empty());
    assert!(reserved_names("my__a__").is_empty());
    assert!(reserved_names("___x___").is_empty());
    assert!(reserved_names("___a_").is_empty());
    assert!(reserved_names("__a___").is_empty());
    assert!(reserved_names("___a__").is_empty());
    assert!(reserved_names("____").is_empty());
    assert!(reserved_names("______").is_empty());
    assert!(reserved_names("'_ and _").is_empty());
}

const WALK_PREFIX: &str = "__CgpDispatchWalk__";

// Property: the postcondition of `dispatch_walk_name`, over every name built from the prefix, a
// trait part, `__`, and a method part, each part empty, plain, or holding `__` or `_`. A trait part
// that holds `__` is split at its own first `__`, since a trait name cannot hold one.
#[test]
fn dispatch_walk_name_splits_the_trait_from_the_method() {
    let parts = ["", "HasArea", "Has__Area", "r#type", "area_of", "a__b"];
    for trait_part in parts {
        for method_part in parts {
            let name = format!("{WALK_PREFIX}{trait_part}__{method_part}");
            let (trait_name, method) = match trait_part.split_once("__") {
                Some((head, tail)) => (head.to_owned(), format!("{tail}__{method_part}")),
                None => (trait_part.to_owned(), method_part.to_owned()),
            };
            let expected = (!trait_name.is_empty() && !method.is_empty())
                .then_some((trait_name.as_str(), method.as_str()));
            assert_eq!(
                dispatch_walk_name(&name, WALK_PREFIX),
                expected,
                "the walk name {name:?}"
            );
        }
    }
}

// Property: a name without the prefix, or with the prefix and no `__` after it, is not a walk's.
#[test]
fn dispatch_walk_name_rejects_other_names() {
    for name in [
        "__CgpDispatchType__HasUnit__Unit",
        "__HasArea__method__area",
        "CgpDispatchWalk__HasArea__area",
        "__CgpDispatchWalk__HasArea",
        "__CgpDispatchWalk__",
    ] {
        assert_eq!(
            dispatch_walk_name(name, WALK_PREFIX),
            None,
            "the name {name:?}"
        );
    }
}

// Property: the postcondition of `elide_generated_lifetimes`: `Some` exactly when `text` holds a
// generated reserved name and each one is a lifetime, with each written as `'_` and every other
// character kept.
#[test]
fn a_generated_lifetime_is_written_as_the_elided_lifetime() {
    let generated = |name: &str| name != "__b__";
    // rustc's insertion for a hidden lifetime, alone and in a whole type.
    assert_eq!(
        elide_generated_lifetimes("'__a__, ", generated).as_deref(),
        Some("'_, ")
    );
    assert_eq!(
        elide_generated_lifetimes("Cow<'__a__, str>", generated).as_deref(),
        Some("Cow<'_, str>")
    );
    // Two generated lifetimes, and one beside a reserved lifetime the source writes, which stays.
    assert_eq!(
        elide_generated_lifetimes("&'__a__ Foo<'__c__>", generated).as_deref(),
        Some("&'_ Foo<'_>")
    );
    assert_eq!(
        elide_generated_lifetimes("Foo<'__a__, '__b__>", generated).as_deref(),
        Some("Foo<'_, '__b__>")
    );
    // No generated name, or a generated name that is not a lifetime, beside a lifetime or alone.
    assert_eq!(elide_generated_lifetimes("Cow<'a, str>", generated), None);
    assert_eq!(elide_generated_lifetimes("Foo<'__b__>", generated), None);
    assert_eq!(
        elide_generated_lifetimes("__Context__: Bar", generated),
        None
    );
    assert_eq!(
        elide_generated_lifetimes("Foo<'__a__, __Context__>", generated),
        None
    );
    // A lifetime whose name only starts like a reserved one is the program's own.
    assert_eq!(elide_generated_lifetimes("Foo<'__a__0>", generated), None);
}
