//! The abstract type that a missing entry would bind, with the statement that binds it, over a
//! program given as a list.

use cargo_cgp_wiring::{
    CanNameMissingComponent as _, CanNameMissingEntry as _, CanNameMissingPath as _, TypeStatement,
    UnboundType,
};

use crate::wiring::fact_cx::TestTy::{self, Named, Path, Primitive};
use crate::wiring::fact_cx::{
    APP, DRAWER, HIDDEN, OLD, OTHER, SCALAR, TAKEN, TestFactCx, UNIT, UNSPELLED, VALUE,
};

const APP_NAME: TestTy = Named("app");
const TYPES: TestTy = Named("types");
const U64: TestTy = Primitive("u64");

/// The type `name` of `trait_name`, and the statement on `key` with the path to import.
type Expected<'a> = Option<(&'a str, &'a str, &'a str, Option<&'a str>)>;

/// Check the abstract type and the statement of a cause against `expected`, for `key`.
fn check(found: (Option<UnboundType>, Option<TypeStatement>), expected: Expected<'_>, key: TestTy) {
    let (unbound, statement) = match expected {
        Some((name, trait_name, key, import)) => (
            Some(UnboundType {
                name: name.to_owned(),
                trait_name: trait_name.to_owned(),
            }),
            Some(TypeStatement {
                key: key.to_owned(),
                import: import.map(str::to_owned),
            }),
        ),
        None => (None, None),
    };
    assert_eq!(found, (unbound, statement), "{key:?}");
}

// Property: a missing key of an abstract type gives the type with the key's arguments, and the
//   statement as the wiring can write it: with an import, by the name in scope, or by a path where
//   another item has the name. A key without a short name that the wiring can write gives neither,
//   and neither does that of another component.
#[test]
fn a_missing_key_gives_its_type_and_its_statement() {
    let cx = TestFactCx { entries: vec![] };
    let value = "Value<NameTag>";
    for (key, expected) in [
        (
            SCALAR,
            Some((
                "Scalar",
                "HasScalarType",
                "Scalar",
                Some("crate::keys::Scalar"),
            )),
        ),
        (UNIT, Some(("Unit", "HasUnitType", "Length", None))),
        (
            TAKEN,
            Some(("Taken", "HasTakenType", "crate::taken::Taken", None)),
        ),
        (
            VALUE,
            Some((value, "HasValueType", value, Some("crate::keys::Value"))),
        ),
        (HIDDEN, None),
        (OLD, None),
        (DRAWER, None),
    ] {
        let cause = cx.missing_component(APP, key);
        check((cause.abstract_type, cause.fix.statement), expected, key);
    }
}

// Property: a missing path to the key of an abstract type gives the trait with the arguments that
//   follow the key, and a statement with the whole path.
// Concern: a statement asks the first type of its path for the key, so one on a path that another
//   type starts is refused.
// Handled: only names may come before the key.
#[test]
fn a_missing_path_gives_the_type_of_its_first_key() {
    let cx = TestFactCx { entries: vec![] };
    let import = Some("crate::keys::Scalar");
    for (path, expected) in [
        (
            Path(&[APP_NAME, TYPES, SCALAR]),
            Some(("Scalar", "HasScalarType", "@app.types.Scalar", import)),
        ),
        (
            Path(&[SCALAR, U64]),
            Some(("Scalar", "HasScalarType<u64>", "@Scalar.u64", import)),
        ),
        (
            Path(&[APP_NAME, UNIT, U64, DRAWER]),
            Some((
                "Unit",
                "HasUnitType<u64, DrawerComponent>",
                "@app.Length.u64.DrawerComponent",
                None,
            )),
        ),
        (
            Path(&[APP_NAME, VALUE, U64]),
            Some((
                "Value<NameTag>",
                "HasValueType<u64>",
                "@app.Value<NameTag>.u64",
                Some("crate::keys::Value"),
            )),
        ),
        (
            Path(&[APP_NAME, TAKEN]),
            Some(("Taken", "HasTakenType", "@app.crate::taken::Taken", None)),
        ),
        (Path(&[Named("MyApp"), SCALAR]), None),
        (Path(&[DRAWER, SCALAR]), None),
        (Path(&[SCALAR, UNSPELLED]), None),
        (Path(&[APP_NAME, HIDDEN]), None),
        (Path(&[APP_NAME, OLD]), None),
        (Path(&[APP_NAME, TYPES]), None),
    ] {
        let cause = cx.missing_path(APP, path);
        check((cause.abstract_type, cause.fix.statement), expected, path);
    }
}

// Property: an entry that a provider's table lacks gives the abstract type of its key or its path
//   whenever the key has a short name, since the message proposes no statement.
#[test]
fn a_missing_entry_gives_the_type_of_its_key() {
    let cx = TestFactCx { entries: vec![] };
    for (key, expected) in [
        (SCALAR, Some(("Scalar", "HasScalarType"))),
        (HIDDEN, Some(("Hidden", "HasHiddenType"))),
        (Path(&[SCALAR, U64]), Some(("Scalar", "HasScalarType<u64>"))),
        (OLD, None),
        (DRAWER, None),
        (U64, None),
    ] {
        let expected = expected.map(|(name, trait_name): (&str, &str)| UnboundType {
            name: name.to_owned(),
            trait_name: trait_name.to_owned(),
        });
        assert_eq!(
            cx.missing_entry(OTHER, key).abstract_type,
            expected,
            "{key:?}"
        );
    }
}
