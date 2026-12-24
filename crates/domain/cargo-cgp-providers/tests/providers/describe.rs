//! The sentences and the codes of causes in what a component is wired to.

use cargo_cgp_providers::{NotAProvider, NotAProviderFix, ProviderForOtherArguments};

use super::support::{Leaf, dependency_tree_leaf};

// Property: a type that is no provider has the sentence and the code that the error-code catalog's
//   `CGP-E115` gives it.
#[test]
fn a_non_provider_has_its_sentence_and_its_code() {
    assert_eq!(
        dependency_tree_leaf(&Leaf::NotAProvider(NotAProvider {
            provider: "QueryBalanceRequest".to_owned(),
            provider_trait: "ApiHandler".to_owned(),
            fix: NotAProviderFix::default(),
        })),
        "[CGP-E115] `QueryBalanceRequest` is not a provider of `ApiHandler`"
    );
}

// Property: a provider for other arguments names the context as its `for`, or the parameter a
//   component argument binds, with several impls as alternatives (the error-code catalog's
//   `CGP-E127`).
#[test]
fn a_provider_for_other_arguments_names_the_argument_it_takes() {
    // The context reads as the `for` of a `#[cgp_impl]` header.
    assert_eq!(
        dependency_tree_leaf(&Leaf::ProviderForOtherArguments(
            ProviderForOtherArguments {
                provider: "GreetPerson".to_owned(),
                provider_trait: "Greeter".to_owned(),
                param: None,
                provided: vec!["Person".to_owned()],
                required: "Robot".to_owned(),
            }
        )),
        "[CGP-E127] `GreetPerson` implements `Greeter` only for `Person`, not `Robot`"
    );
    // A component argument reads as the parameter it binds, and several impls as alternatives.
    assert_eq!(
        dependency_tree_leaf(&Leaf::ProviderForOtherArguments(
            ProviderForOtherArguments {
                provider: "ComputeArea".to_owned(),
                provider_trait: "Computer".to_owned(),
                param: Some("Input".to_owned()),
                provided: vec!["Circle".to_owned(), "Rectangle".to_owned()],
                required: "Square".to_owned(),
            }
        )),
        "[CGP-E127] `ComputeArea` implements `Computer` only with `Input = Circle` or `Input = Rectangle`, not `Input = Square`"
    );
}
