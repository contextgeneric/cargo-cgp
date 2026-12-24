//! Tests for the `#[cgp_impl]` header-trait misuse wording.
//!
//! Each mistake's header and help are pure functions over its rustc-free model, so they are driven
//! directly over hand-built values, with no compiler and no diagnostic wrapper. The driver fills
//! the same models in from the live `TyCtxt` using the consumer- and provider-trait fingerprints.
//! The mistakes word to distinct codes and distinct fixes: a consumer trait named where the
//! provider trait belongs, in the header (`[CGP-E032]`) or in an inner-provider bound
//! (`[CGP-E034]`), each naming the provider trait to use, and a trait that is not a CGP component
//! at all (`[CGP-E033]`, with no provider trait to name).

use cargo_cgp_trait_misuse::{
    ConsumerTraitInProviderBound, ConsumerTraitInProviderImpl, NonCgpTraitInCgpImpl,
    consumer_trait_in_provider_bound_help, consumer_trait_in_provider_impl_help,
    non_cgp_trait_in_cgp_impl_help, plan_consumer_trait_in_provider_bound,
    plan_consumer_trait_in_provider_impl, plan_non_cgp_trait_in_cgp_impl,
};

#[test]
fn consumer_trait_names_the_provider_to_use() {
    let misuse = ConsumerTraitInProviderImpl {
        consumer: "CanCalculateArea".to_owned(),
        provider: "AreaCalculator".to_owned(),
        arguments: Vec::new(),
    };
    assert_eq!(
        plan_consumer_trait_in_provider_impl(&misuse),
        "[CGP-E032] `CanCalculateArea` is a consumer trait, but a `#[cgp_impl]` provider must \
         implement its provider trait `AreaCalculator`",
    );
    assert_eq!(
        consumer_trait_in_provider_impl_help(&misuse),
        "change the impl header to target the provider trait: `impl AreaCalculator` (not `impl CanCalculateArea`)",
    );
}

#[test]
fn non_cgp_trait_has_no_provider_to_suggest() {
    let misuse = NonCgpTraitInCgpImpl {
        trait_name: "Greet".to_owned(),
    };
    assert_eq!(
        plan_non_cgp_trait_in_cgp_impl(&misuse),
        "[CGP-E033] `#[cgp_impl]` can only implement a CGP component's provider trait, but `Greet` \
         is not a CGP component",
    );
    assert_eq!(
        non_cgp_trait_in_cgp_impl_help(&misuse),
        "make `Greet` a component, as in `#[cgp_component(GreetProvider)]`, and implement its \
         provider trait here (`impl GreetProvider`), or drop `#[cgp_impl]` and write a plain \
         `impl` if it is an ordinary trait",
    );
}

#[test]
fn consumer_trait_in_a_provider_bound() {
    let misuse = ConsumerTraitInProviderBound {
        consumer: "CanCalculateArea".to_owned(),
        provider: "AreaCalculator".to_owned(),
        arguments: Vec::new(),
    };
    assert_eq!(
        plan_consumer_trait_in_provider_bound(&misuse),
        "[CGP-E034] `CanCalculateArea` is a consumer trait and cannot bound an inner provider; a \
         higher-order provider imports its provider trait `AreaCalculator`",
    );
    assert_eq!(
        consumer_trait_in_provider_bound_help(&misuse),
        "name the provider trait in the bound, idiomatically `#[use_provider(… : AreaCalculator)]` \
         (not the consumer trait `CanCalculateArea`)",
    );
}

// Property: for all consumer-trait misuses with written arguments `args`, the help names the
// provider trait as `provider<args>`, in the order written, and a header help names the consumer
// trait it replaces as `consumer<args>`; with no arguments each name is bare, as the tests above
// check. A trait named without the arguments its component takes does not compile (`E0107`), so the
// help names what the reader can type.
#[test]
fn a_generic_component_is_named_with_the_arguments_written() {
    let arguments = vec!["'a".to_owned(), "Text".to_owned()];
    let header = ConsumerTraitInProviderImpl {
        consumer: "CanRead".to_owned(),
        provider: "Reader".to_owned(),
        arguments: arguments.clone(),
    };
    assert_eq!(
        consumer_trait_in_provider_impl_help(&header),
        "change the impl header to target the provider trait: `impl Reader<'a, Text>` (not `impl \
         CanRead<'a, Text>`)",
    );
    let bound = ConsumerTraitInProviderBound {
        consumer: "CanRead".to_owned(),
        provider: "Reader".to_owned(),
        arguments,
    };
    assert_eq!(
        consumer_trait_in_provider_bound_help(&bound),
        "name the provider trait in the bound, idiomatically `#[use_provider(… : Reader<'a, Text>)]` \
         (not the consumer trait `CanRead`)",
    );
    assert_eq!(
        plan_consumer_trait_in_provider_bound(&bound),
        "[CGP-E034] `CanRead` is a consumer trait and cannot bound an inner provider; a \
         higher-order provider imports its provider trait `Reader`",
        "the header names the traits bare",
    );
}
