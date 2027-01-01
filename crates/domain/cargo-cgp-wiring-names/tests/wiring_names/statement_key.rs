//! Tests for the decision on the key of a `type` statement.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::BoundType;
use cargo_cgp_wiring_names::{
    ClassifyStatementKey as _, NamedInStatement, SimilarShortName, StatementKey, StatementKeyError,
    StatementOnOtherKey,
};

use crate::wiring_names::names_cx::{At, GREETER, NamesCx, program};

/// Where the key of each test is.
const KEY: At = At(10, "Error");

/// The key of a statement of `App` that names the type `ty`.
fn other_type(ty: &'static str, name: &str) -> StatementKey<NamesCx> {
    StatementKey::<NamesCx>::OtherType {
        ty,
        name: Some(name.to_owned()),
        impl_did: "App",
    }
}

/// The abstract type with the short name `name` in the module `module`.
fn bound(module: &str, name: &str) -> BoundType<NamesCx> {
    let path = |item: String| -> &'static str { Box::leak(item.into_boxed_str()) };
    BoundType::<NamesCx> {
        consumer: path(format!("{module}::Has{name}Type")),
        assoc: path(format!("{module}::Has{name}Type::{name}")),
        short_name: Some(path(format!("{module}::provider::{name}"))),
    }
}

/// What the decision makes of the error at [`KEY`] in a program with the statements `keys` there
/// and the abstract types `short_names`.
fn classify(
    keys: Vec<StatementKey<NamesCx>>,
    short_names: Vec<BoundType<NamesCx>>,
    error: StatementKeyError,
) -> Option<Claim<StatementOnOtherKey>> {
    let cx = NamesCx {
        statements: keys.into_iter().map(|key| (KEY, key)).collect(),
        short_names,
        ..program(&[GREETER])
    };
    cx.classify_statement_key(KEY, error)
}

/// The report on a statement that names `named`, without a similar key.
fn report(named: NamedInStatement) -> Option<Claim<StatementOnOtherKey>> {
    Some(Claim::Take(StatementOnOtherKey {
        named,
        keys: Vec::new(),
    }))
}

// Property: the error on a wrong key is reported by what the key names: a trait, the key of another
//   component with its consumer trait, or any other type.
#[test]
fn a_wrong_key_is_reported_by_what_it_names() {
    let wrong = StatementKeyError::WrongKey;
    let named = NamedInStatement::Type("std::fmt::Error".to_owned());
    assert_eq!(
        classify(vec![other_type("std::fmt::Error", "Error")], vec![], wrong),
        report(named),
    );
    let named = NamedInStatement::Component {
        component: GREETER.marker.to_owned(),
        consumer: "CanGreet".to_owned(),
    };
    let key = other_type(GREETER.marker, "GreeterComponent");
    assert_eq!(classify(vec![key], vec![], wrong), report(named));
    let key = StatementKey::<NamesCx>::Trait {
        name: "Error".to_owned(),
        impl_did: "App",
    };
    let named = NamedInStatement::Trait("Error".to_owned());
    assert_eq!(classify(vec![key], vec![], wrong), report(named));
}

// Property: for both errors and each list of up to two keys at one place: the error on a wrong key
//   is reported exactly when one of the keys is wrong, and another error is dropped exactly when
//   each of them is, and there is one.
// Concern: a right key can miss its own requirement at the place of a wrong one, where one macro
//   writes both statements, and a drop would lose that error.
// Handled: one right key at the place keeps the error.
#[test]
fn an_error_is_dropped_only_where_each_key_is_wrong() {
    let key = |is_wrong: bool| {
        if is_wrong {
            other_type("Label", "Label")
        } else {
            StatementKey::<NamesCx>::Right
        }
    };
    for wrong in [
        vec![],
        vec![true],
        vec![false],
        vec![true, true],
        vec![true, false],
        vec![false, true],
        vec![false, false],
    ] {
        let keys = || wrong.iter().map(|&is_wrong| key(is_wrong)).collect();
        let claim = classify(keys(), vec![], StatementKeyError::WrongKey);
        let any = wrong.contains(&true);
        assert_eq!(matches!(claim, Some(Claim::Take(_))), any, "{wrong:?}");
        assert_eq!(claim.is_some(), any, "{wrong:?}");

        let claim = classify(keys(), vec![], StatementKeyError::Requirement);
        let all = !wrong.is_empty() && !wrong.contains(&false);
        assert_eq!(claim, all.then_some(Claim::Drop), "{wrong:?}");
    }
}

// Property: the report has each key with the short name that the program wrote, and that the
//   module of the statement can import. Keys of other names, and a name that no key has, give none.
#[test]
fn the_keys_of_the_written_name_are_offered() {
    let similar = |key, unreachable| {
        let cx = NamesCx {
            statements: vec![(KEY, key)],
            short_names: vec![
                bound("first", "Unit"),
                bound("second", "Unit"),
                bound("third", "Color"),
            ],
            unreachable,
            ..program(&[])
        };
        match cx.classify_statement_key(KEY, StatementKeyError::WrongKey) {
            Some(Claim::Take(mistake)) => mistake.keys,
            _ => panic!("the key is reported"),
        }
    };
    let offered = |path: &str| SimilarShortName {
        consumer: "HasUnitType".to_owned(),
        path: path.to_owned(),
    };
    let first = offered("crate::first::provider::Unit");
    let second = offered("crate::second::provider::Unit");
    assert_eq!(
        similar(other_type("Unit", "Unit"), vec![]),
        [first.clone(), second]
    );
    assert_eq!(
        similar(other_type("Unit", "Unit"), vec!["second::provider::Unit"]),
        [first],
    );
    assert_eq!(similar(other_type("Scalar", "Scalar"), vec![]), []);
    let unnamed = StatementKey::<NamesCx>::OtherType {
        ty: "(u8, u16)",
        name: None,
        impl_did: "App",
    };
    assert_eq!(similar(unnamed, vec![]), []);
}
