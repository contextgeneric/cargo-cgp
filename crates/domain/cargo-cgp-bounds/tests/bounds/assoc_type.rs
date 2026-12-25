//! The cause that an associated type of another type is, over a program given as lists.

use cargo_cgp_bounds::{
    AssocTypeMismatch, CanNameAssocTypeMismatch as _, DispatchMismatchOwner, DispatchedOwner,
};
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::ProjectionMismatch;

use super::fact_cx::TestTy::{self, Key, Named};
use super::fact_cx::{TestBound, TestFactCx};

/// The associated type that the tests require to be another one.
const ERROR: TestTy = Named("<App as HasErrorType>::Error");

/// A program where `App` gives `String` for [`ERROR`], which it chooses by a key.
fn program() -> TestFactCx {
    TestFactCx {
        settled: vec![(ERROR, Named("String"))],
        abstract_types: vec![("HasErrorType", Key("ErrorTypeProviderComponent"))],
        ..TestFactCx::default()
    }
}

/// The requirement that [`ERROR`] is `expected`.
fn requiring(expected: TestTy) -> ProjectionMismatch<TestFactCx> {
    ProjectionMismatch::<TestFactCx> {
        trait_ref: bound(Named("App"), "HasErrorType"),
        trait_did: "HasErrorType",
        owner: Named("App"),
        assoc_did: "Error",
        alias: ERROR,
        expected,
    }
}

fn bound(ty: TestTy, trait_name: &'static str) -> TestBound {
    TestBound {
        ty,
        trait_name,
        arg: None,
    }
}

/// The cause that `App` gives `String` where `AppError` is required.
fn cause() -> AssocTypeMismatch {
    AssocTypeMismatch {
        assoc: "Error".to_owned(),
        trait_name: "HasErrorType".to_owned(),
        owner: "App".to_owned(),
        expected: "AppError".to_owned(),
        expected_normalized: None,
        actual: "String".to_owned(),
        component: Some("ErrorTypeProviderComponent".to_owned()),
        dispatch: None,
    }
}

/// The cause that `cx` names for `mismatch` in a failure about `App`.
fn found(
    cx: &TestFactCx,
    mismatch: &ProjectionMismatch<TestFactCx>,
    parent: Option<TestBound>,
) -> Option<AssocTypeMismatch> {
    match cx.assoc_type_mismatch(mismatch, Named("App"), parent) {
        Claim::Take(cause) => Some(cause),
        Claim::Drop => None,
    }
}

// Property: the cause names the owner, the type that it gives, and the required one. The key that
//   chooses the type goes with it, by its declared name, exactly where the trait has one.
#[test]
fn a_mismatch_names_both_types_and_the_key() {
    let mut cx = program();
    let mismatch = requiring(Named("AppError"));
    let parent = Some(bound(Named("LoadOrFail"), "Loader"));
    assert_eq!(found(&cx, &mismatch, parent), Some(cause()));
    assert_eq!(found(&cx, &mismatch, None), Some(cause()));
    cx.abstract_types.clear();
    let ordinary = AssocTypeMismatch {
        component: None,
        ..cause()
    };
    assert_eq!(found(&cx, &mismatch, parent), Some(ordinary));
}

// Property: a required type that names another associated type keeps that form, with the type that
//   it resolves to beside it. One that the program does not settle has nothing beside it.
#[test]
fn a_required_type_has_its_resolved_form_beside_it() {
    let form = "Tx<<App as HasDbType>::Db>";
    let mut cx = program();
    cx.settled.push((Named(form), Named("Tx<Postgres>")));
    let expected = |normalized: Option<&str>| {
        Some(AssocTypeMismatch {
            expected: form.to_owned(),
            expected_normalized: normalized.map(str::to_owned),
            ..cause()
        })
    };
    let mismatch = requiring(Named(form));
    assert_eq!(found(&cx, &mismatch, None), expected(Some("Tx<Postgres>")));
    cx.open.push(Named(form));
    assert_eq!(found(&cx, &mismatch, None), expected(None));
}

// Property: a type of the owner that the program does not settle reads as `_`.
#[test]
fn an_unsettled_type_reads_as_unknown() {
    let mut cx = program();
    cx.open.push(ERROR);
    let unknown = AssocTypeMismatch {
        actual: "_".to_owned(),
        ..cause()
    };
    let mismatch = requiring(Named("AppError"));
    assert_eq!(found(&cx, &mismatch, None), Some(unknown));
}

// Property: below a step of a dispatch, the cause names what gives the variant's type with the
//   trait that it implements, and says which of the two kinds it is. The type that it gives is
//   still that of the mismatch.
#[test]
fn a_dispatched_variant_names_what_gives_its_type() {
    let mut cx = program();
    let owner = DispatchedOwner::<TestFactCx> {
        owner: Named("Pen"),
        kind: DispatchMismatchOwner::PayloadImpl,
        trait_did: "CanSummarize",
    };
    cx.steps.push(("SummarizeStep", owner));
    let mismatch = requiring(Named("AppError"));
    let dispatched = AssocTypeMismatch {
        trait_name: "CanSummarize".to_owned(),
        owner: "Pen".to_owned(),
        dispatch: Some(DispatchMismatchOwner::PayloadImpl),
        ..cause()
    };
    let step = bound(Named("Item"), "SummarizeStep");
    assert_eq!(found(&cx, &mismatch, Some(step)), Some(dispatched));
    let other = bound(Named("Item"), "Summarizer");
    assert_eq!(found(&cx, &mismatch, Some(other)), Some(cause()));
}

// Concern: the `Delegate` of a lookup in a provider's own table can differ from the required one
//   only because the lookup was tried in the wrong table.
// Handled: a mismatch on a lookup that is a dead-end has no cause, and any other lookup has one.
#[test]
fn a_dead_end_lookup_has_no_cause() {
    let mut cx = program();
    cx.dead_ends.push(Named("GreetHello"));
    let on = |table| ProjectionMismatch::<TestFactCx> {
        trait_ref: bound(table, "DelegateComponent"),
        trait_did: "DelegateComponent",
        owner: table,
        assoc_did: "Delegate",
        ..requiring(Named("AppError"))
    };
    assert_eq!(found(&cx, &on(Named("GreetHello")), None), None);
    let delegate = AssocTypeMismatch {
        assoc: "Delegate".to_owned(),
        trait_name: "DelegateComponent".to_owned(),
        component: None,
        ..cause()
    };
    assert_eq!(found(&cx, &on(Named("App")), None), Some(delegate));
}
