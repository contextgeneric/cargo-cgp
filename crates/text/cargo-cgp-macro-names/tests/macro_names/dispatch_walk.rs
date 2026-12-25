//! Tests for reading a dispatch walk's name.

use cargo_cgp_macro_names::dispatch_walk_name;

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
