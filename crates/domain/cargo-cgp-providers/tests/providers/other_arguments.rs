//! The argument that a provider does not implement its trait for, over a program given as lists.

use cargo_cgp_providers::{CanFindOtherArguments as _, ProviderForOtherArguments};

use crate::providers::fact_cx::TestTy::{self, Lifetime, Named, Param};
use crate::providers::fact_cx::{APP, TestBound, TestComponent, TestFactCx};

const OTHER: TestTy = Named("Other");
const TEXT: TestTy = Named("String");
const BYTE: TestTy = Named("u8");
const SHOW: TestTy = Named("Show");

/// A program with the component of `Shower<'a, Context, Value>`, and with impls of it for `Show`,
/// each with the context and the value that it takes.
fn program(impls: &[(&'static str, &'static [TestTy; 3])]) -> TestFactCx {
    let shower = TestComponent {
        provider_trait: "Shower",
        consumer_trait: None,
        params: &["'a", "Context", "Value"],
    };
    TestFactCx {
        components: vec![shower],
        impls: impls
            .iter()
            .map(|&(name, args)| (name, required(SHOW, args)))
            .collect(),
        ..TestFactCx::default()
    }
}

/// The obligation that `ty` implements `Shower` for `args`.
fn required(ty: TestTy, args: &'static [TestTy; 3]) -> TestBound {
    TestBound {
        ty,
        trait_name: "Shower",
        args,
    }
}

/// The cause that `Show` implements `Shower` for `provided` at `param` alone, and not `required`.
fn cause(
    param: Option<&str>,
    provided: &[&str],
    required: &str,
) -> Option<ProviderForOtherArguments> {
    Some(ProviderForOtherArguments {
        provider: "Show".to_owned(),
        provider_trait: "Shower".to_owned(),
        param: param.map(str::to_owned),
        provided: provided.iter().map(|&ty| ty.to_owned()).collect(),
        required: required.to_owned(),
    })
}

// Property: the one argument that no impl accepts is named, with its parameter, or with none for
//   the context, which a lifetime of the component can stand before.
#[test]
fn the_one_rejected_argument_is_named() {
    let cx = program(&[("text", &[Lifetime, APP, TEXT])]);
    let find = |args| cx.provider_for_other_arguments(required(SHOW, args));
    assert_eq!(
        find(&[Lifetime, APP, BYTE]),
        cause(Some("Value"), &["String"], "u8")
    );
    assert_eq!(
        find(&[Lifetime, OTHER, TEXT]),
        cause(None, &["App"], "Other")
    );
}

// Property: no argument is named when every one is accepted, or when several are not.
#[test]
fn several_rejected_arguments_or_none_name_nothing() {
    let cx = program(&[("text", &[Lifetime, APP, TEXT])]);
    let find = |args| cx.provider_for_other_arguments(required(SHOW, args));
    assert_eq!(find(&[Lifetime, OTHER, BYTE]), None);
    assert_eq!(find(&[Lifetime, APP, TEXT]), None);
}

// Property: an argument is accepted when any impl takes it, whatever else that impl takes, so two
//   impls can accept one argument each.
#[test]
fn each_argument_is_judged_over_all_impls() {
    let cx = program(&[
        ("text", &[Lifetime, APP, TEXT]),
        ("byte", &[Lifetime, OTHER, BYTE]),
    ]);
    let find = |args| cx.provider_for_other_arguments(required(SHOW, args));
    assert_eq!(find(&[Lifetime, OTHER, TEXT]), None);
    assert_eq!(
        find(&[Lifetime, OTHER, Named("bool")]),
        cause(Some("Value"), &["String", "u8"], "bool")
    );
}

// Property: what the impls take is listed in their order, and each once.
#[test]
fn what_the_impls_take_is_listed_once() {
    let cx = program(&[
        ("text", &[Lifetime, APP, TEXT]),
        ("byte", &[Lifetime, APP, BYTE]),
        ("any", &[Lifetime, APP, Param]),
    ]);
    let context = cx.provider_for_other_arguments(required(SHOW, &[Lifetime, OTHER, BYTE]));
    assert_eq!(context, cause(None, &["App"], "Other"));
}

// Property: a provider without an impl for its own type names nothing. An impl for another type,
//   or of another trait, is none.
#[test]
fn a_provider_without_an_impl_of_its_own_names_nothing() {
    let args = &[Lifetime, APP, BYTE];
    assert_eq!(
        program(&[]).provider_for_other_arguments(required(SHOW, args)),
        None
    );
    let cx = program(&[("text", &[Lifetime, APP, TEXT])]);
    assert_eq!(
        cx.provider_for_other_arguments(required(Named("Hide"), args)),
        None
    );
}

// Property: nothing is named for an obligation that holds an unknown type, or for one of a trait
//   that is no provider trait.
#[test]
fn an_unknown_type_or_an_ordinary_trait_names_nothing() {
    let mut cx = program(&[("text", &[Lifetime, APP, TEXT])]);
    let unknown = required(SHOW, &[Lifetime, Param, BYTE]);
    assert_eq!(cx.provider_for_other_arguments(unknown), None);
    cx.components.clear();
    let ordinary = required(SHOW, &[Lifetime, APP, BYTE]);
    assert_eq!(cx.provider_for_other_arguments(ordinary), None);
}
