//! The cause that an abstract type's bound is, over a program given as lists.

use cargo_cgp_bounds::{AbstractTypeBound, CanNameAbstractTypeBound as _};

use super::fact_cx::TestTy::{self, Key, Named, UseDyn, UseType, UseTypeOfKey};
use super::fact_cx::{TestBound, TestFactCx};

/// A program with the abstract types of `HasScalarType` and `HasUnitType`, and the component of
/// `Greeter`, which declares no type.
fn program() -> TestFactCx {
    TestFactCx {
        components: vec![
            ("ScalarProvider", "HasScalarType"),
            ("UnitProvider", "HasUnitType"),
            ("Greeter", "CanGreet"),
        ],
        abstract_types: vec![
            ("HasScalarType", Key("ScalarProvider")),
            ("HasUnitType", Key("UnitProvider")),
        ],
        ..TestFactCx::default()
    }
}

/// The requirement that `ty` implements `Copy`.
fn copy(ty: TestTy) -> TestBound {
    TestBound {
        ty,
        trait_name: "Copy",
        arg: None,
    }
}

/// The obligation that `provider` implements `trait_name` for `App`.
fn serves_app(provider: TestTy, trait_name: &'static str) -> Option<TestBound> {
    Some(TestBound {
        ty: provider,
        trait_name,
        arg: Some(Named("App")),
    })
}

/// The cause that `HasScalarType` requires `required` of `String` on `App`.
fn string_misses(required: &str) -> AbstractTypeBound {
    AbstractTypeBound {
        name: "Given".to_owned(),
        trait_name: "HasScalarType".to_owned(),
        context: "App".to_owned(),
        ty: "String".to_owned(),
        required: required.to_owned(),
        is_own_key: false,
    }
}

// Property: a bound on the type that `UseType` gives for an abstract type names the abstract type,
//   its trait with the arguments of the lookup, the context, and the bound with its arguments.
#[test]
fn a_bound_directly_below_use_type_names_the_abstract_type() {
    let mut cx = program();
    let parent = serves_app(UseType("String"), "ScalarProvider");
    let found = cx.abstract_type_bound(copy(Named("String")), parent);
    assert_eq!(found, Some(string_misses("Copy")));
    let from = TestBound {
        ty: Named("String"),
        trait_name: "From",
        arg: Some(Named("f64")),
    };
    let found = cx.abstract_type_bound(from, parent);
    assert_eq!(found, Some(string_misses("From<f64>")));
    cx.params = vec![Named("u32"), Named("u64")];
    let found = cx.abstract_type_bound(copy(Named("String")), parent);
    let cause = AbstractTypeBound {
        trait_name: "HasScalarType<u32, u64>".to_owned(),
        ..string_misses("Copy")
    };
    assert_eq!(found, Some(cause));
}

// Property: no other bound is one of an abstract type: one on another type than `UseType` gives, as
//   one two steps below is, one below another provider or without an obligation above it, and one
//   below `UseType` for a component that declares no type or for a trait of no component.
#[test]
fn another_bound_is_no_abstract_types() {
    let cx = program();
    let string = copy(Named("String"));
    for (bound, parent) in [
        (
            copy(Named("u8")),
            serves_app(UseType("String"), "ScalarProvider"),
        ),
        (string, None),
        (string, serves_app(Named("GiveString"), "ScalarProvider")),
        (string, serves_app(UseDyn(Some("string")), "ScalarProvider")),
        (string, serves_app(UseType("String"), "Greeter")),
        (string, serves_app(UseType("String"), "Waver")),
    ] {
        assert_eq!(cx.abstract_type_bound(bound, parent), None, "{parent:?}");
    }
}

// Property: a type is told as the own key exactly when it is the key of the same abstract type. The
//   key of another one is an ordinary type.
#[test]
fn only_the_same_key_is_the_own_key() {
    let cx = program();
    for (key, is_own_key) in [
        ("ScalarProvider", true),
        ("UnitProvider", false),
        ("Greeter", false),
    ] {
        let parent = serves_app(UseTypeOfKey(key), "ScalarProvider");
        let found = cx.abstract_type_bound(copy(Key(key)), parent);
        let cause = AbstractTypeBound {
            ty: format!("keys::{key}"),
            is_own_key,
            ..string_misses("Copy")
        };
        assert_eq!(found, Some(cause), "{key}");
    }
}
