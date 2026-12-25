//! What serves the place of a misused provider of CGP's own, over a program given as lists.

use cargo_cgp_providers::{CanDecideCoreProviderHint as _, CoreProviderHint};

use crate::providers::fact_cx::TestTy::{self, Applied, Named, Param};
use crate::providers::fact_cx::{APP, TestBound, TestComponent, TestFactCx};

const USE_FIELD: TestTy = Applied("UseField", "Tag");
const USE_DELEGATE: TestTy = Applied("UseDelegate", "Table");
const USE_DISPATCH: TestTy = Named("UseDispatch");
const USE_DYN: TestTy = Applied("UseDyn", "Tag");
const USE_FIELDS: TestTy = Named("UseFields");
const REDIRECT: TestTy = Named("RedirectLookup");

/// A bound of the trait `Shower`.
fn shower(ty: TestTy, args: &'static [TestTy]) -> TestBound {
    TestBound {
        ty,
        trait_name: "Shower",
        args,
    }
}

/// A program with the component of `Shower`, whose provider trait takes `params`, and with an impl
/// of it for each of `impls`.
fn program(params: &'static [&'static str], impls: &[TestBound]) -> TestFactCx {
    let component = TestComponent {
        provider_trait: "Shower",
        consumer_trait: Some("CanShow"),
        params,
    };
    TestFactCx {
        components: vec![component],
        impls: impls.iter().map(|&bound| ("impl", bound)).collect(),
        ..TestFactCx::default()
    }
}

// Property: `UseFields` is named for `UseField` exactly when it serves the place, and not only has
//   an impl for another context.
#[test]
fn use_fields_is_confirmed_for_the_place() {
    let hint = |impls: &[TestBound]| {
        let cx = program(&["Context"], impls);
        cx.core_provider_hint(shower(USE_FIELD, &[APP]))
    };
    let serving = shower(USE_FIELDS, &[APP]);
    assert_eq!(hint(&[serving]), Some(CoreProviderHint::UseFields));
    assert_eq!(hint(&[shower(USE_FIELDS, &[Named("Other")])]), None);
    assert_eq!(hint(&[shower(REDIRECT, &[APP])]), None);
}

// Property: an `open` statement is named for `UseDelegate` exactly when it can route the component,
//   and the component has a parameter to dispatch on. A lifetime is none.
#[test]
fn an_open_statement_needs_a_route_and_a_parameter() {
    let redirect = shower(REDIRECT, &[Param]);
    let hint = |params, impls: &[TestBound]| {
        program(params, impls).core_provider_hint(shower(USE_DELEGATE, &[APP]))
    };
    let open = |params: &[&str]| {
        Some(CoreProviderHint::OpenDispatch {
            component: "ShowerComponent".to_owned(),
            params: params.iter().map(|&param| param.to_owned()).collect(),
        })
    };
    assert_eq!(
        hint(&["Context", "Style", "Value"], &[redirect]),
        open(&["Style", "Value"])
    );
    assert_eq!(
        hint(&["'a", "Context", "Value"], &[redirect]),
        open(&["Value"])
    );
    assert_eq!(hint(&["'a", "Context"], &[redirect]), None);
    assert_eq!(hint(&["Context", "Value"], &[]), None);
}

// Property: the attribute that `UseDispatch` or `UseDyn` needs is named with the consumer trait
//   that takes it, and not where the component has none.
#[test]
fn an_attribute_is_named_with_its_consumer_trait() {
    let mut cx = program(&["Context"], &[]);
    let consumer = "CanShow".to_owned();
    assert_eq!(
        cx.core_provider_hint(shower(USE_DISPATCH, &[APP])),
        Some(CoreProviderHint::DeriveDispatch {
            consumer: consumer.clone()
        })
    );
    assert_eq!(
        cx.core_provider_hint(shower(USE_DYN, &[APP])),
        Some(CoreProviderHint::DeriveDyn { consumer })
    );
    cx.components[0].consumer_trait = None;
    for provider in [USE_DISPATCH, USE_DYN] {
        assert_eq!(cx.core_provider_hint(shower(provider, &[APP])), None);
    }
}

// Property: a type that is none of CGP's own providers gets no answer, and neither does a place
//   with a type that is not known, whatever would serve them.
#[test]
fn another_type_or_an_unknown_one_gets_no_answer() {
    let impls = [shower(USE_FIELDS, &[Param]), shower(REDIRECT, &[Param])];
    let cx = program(&["Context", "Value"], &impls);
    assert_eq!(cx.core_provider_hint(shower(Named("Ada"), &[APP])), None);
    for provider in [USE_FIELD, USE_DELEGATE, USE_DISPATCH, USE_DYN] {
        let unknown = shower(provider, &[Param]);
        assert_eq!(cx.core_provider_hint(unknown), None, "{provider:?}");
    }
}
