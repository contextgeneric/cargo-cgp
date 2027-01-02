//! The `type` statement that serves in place of an entry, over a program given as lists.

use cargo_cgp_facts::BoundType;
use cargo_cgp_providers::{
    CanFindWrappingAdapters as _, CanWriteEntryStatement as _, EntryStatement,
};
use cargo_cgp_wiring::{ShortNamePlace, TypeStatement};

use crate::providers::fact_cx::TestTy::{self, Applied, Named, Path};
use crate::providers::fact_cx::{APP, TestBound, TestComponent, TestFactCx, entry};

/// The key of the component that the tests wire.
const SCALAR: TestTy = Named("ScalarTypeProviderComponent");

/// The obligation that `ty` provides the type of `App`.
fn scalar_type(ty: TestTy) -> TestBound {
    TestBound {
        ty,
        trait_name: "ScalarTypeProvider",
        args: &[APP],
    }
}

/// A program where `UseType` adapts `Float` to the abstract type `Scalar`, whose short name has
/// the place `place`, and `App` has an entry of `key` for `wired`.
fn program(key: TestTy, wired: &'static str, place: ShortNamePlace) -> TestFactCx {
    TestFactCx {
        components: vec![TestComponent {
            provider_trait: "ScalarTypeProvider",
            consumer_trait: Some("HasScalarType"),
            params: &["Context"],
        }],
        adapters: vec![("ScalarTypeProvider", "UseType")],
        impls: vec![("serves", scalar_type(Applied("UseType", "Float")))],
        entries: vec![entry(key, wired)],
        bound_types: vec![(
            SCALAR,
            BoundType::<TestFactCx> {
                consumer: "HasScalarType",
                assoc: "Scalar",
                short_name: Some("Scalar"),
            },
        )],
        short_name_place: Some(place),
        ..TestFactCx::default()
    }
}

/// The statement that `cx` has for `Float`.
fn statement(cx: &TestFactCx) -> Option<EntryStatement> {
    let parent = scalar_type(Named("Float"));
    cx.entry_statement(parent, &cx.wrapping_adapters(parent))
}

/// The place of a short name that is in scope.
fn in_scope() -> ShortNamePlace {
    ShortNamePlace::InScope("Scalar".to_owned())
}

// Property: the entry of a plain key that maps to the type has a statement, by the short name as
//   the wiring can write it, with an import where it lacks one. There is none where no path leads
//   to the short name.
#[test]
fn an_entry_of_the_plain_key_has_a_statement() {
    let path = "crate::scalar_type_provider::Scalar";
    for (place, expected) in [
        (in_scope(), Some(("Scalar", None))),
        (
            ShortNamePlace::Import {
                name: "Scalar".to_owned(),
                path: path.to_owned(),
            },
            Some(("Scalar", Some(path))),
        ),
        (ShortNamePlace::ByPath(path.to_owned()), Some((path, None))),
        (ShortNamePlace::OutOfReach, None),
    ] {
        let found = statement(&program(SCALAR, "Float", place.clone()));
        let expected = expected.map(|(key, import)| EntryStatement {
            statement: TypeStatement {
                key: key.to_owned(),
                import: import.map(str::to_owned),
            },
            ty: "Float".to_owned(),
        });
        assert_eq!(found, expected, "{place:?}");
    }
}

// Property: no other entry has a statement: one by a path, and one that maps the key to another
//   provider, as where the type is wired in another table.
// Concern: a statement on the plain key beside a path would conflict with the namespace that
//   redirects the key.
#[test]
fn an_entry_elsewhere_has_no_statement() {
    for (key, wired) in [(Path("Scalar"), "Float"), (SCALAR, "Types")] {
        let cx = program(key, wired, in_scope());
        assert_eq!(cx.wrapping_adapters(scalar_type(Named("Float"))).len(), 1);
        assert_eq!(statement(&cx), None, "{key:?} to `{wired}`");
    }
}

// Property: the statement takes the place of `UseType` alone. There is none where another adapter
//   serves too, where another one is the only one, or where the key has no short name, as with
//   `cgp` 0.8.0.
#[test]
fn a_statement_stands_for_use_type_alone() {
    let mut several = program(SCALAR, "Float", in_scope());
    several.adapters.push(("ScalarTypeProvider", "Wrap"));
    let by_wrap = scalar_type(Applied("Wrap", "Float"));
    several.impls.push(("wraps", by_wrap));
    assert_eq!(statement(&several), None, "two adapters");
    let mut other = program(SCALAR, "Float", in_scope());
    other.adapters.push(("ScalarTypeProvider", "Wrap"));
    other.impls = vec![("wraps", by_wrap)];
    assert_eq!(statement(&other), None, "another adapter");
    let mut older = program(SCALAR, "Float", in_scope());
    older.bound_types[0].1.short_name = None;
    assert_eq!(statement(&older), None, "a key without a short name");
}
