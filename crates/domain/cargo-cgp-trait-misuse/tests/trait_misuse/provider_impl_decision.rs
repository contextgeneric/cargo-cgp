//! Tests for the decision on a provider impl written without its macro, over a program given as
//! lists.

use cargo_cgp_trait_misuse::{
    ClassifyProviderImplWithoutMacro as _, DetectedMacrolessImpl, ImplForType,
    ProviderImplWithoutMacro, SelfType,
};

use crate::trait_misuse::misuse_cx::{At, Component, ProgramCx, at, shop};

/// The place of the type that the impls are for.
const CARET: (u32, u32) = (120, 124);

/// An impl by hand of `Greeter` for the provider `shop::Unit`, which has no marker.
fn by_hand() -> ImplForType<ProgramCx> {
    ImplForType::<ProgramCx> {
        self_type: SelfType::<ProgramCx>::Provider("shop::Unit"),
        trait_did: Some("shop::Greeter"),
        is_header_from_macro: false,
        params: vec!["Context".to_owned()],
    }
}

/// The program whose impls at the caret are `impls`. It has the marker of `shop::Marked` for
/// `Greeter`, and a component whose key is a tuple.
fn program(impls: &[ImplForType<ProgramCx>]) -> ProgramCx {
    let mut program = shop();
    let caret: At = at(CARET.0, CARET.1);
    program.type_impls = impls.iter().map(|found| (caret, found.clone())).collect();
    program.markers = vec![("shop::Marked", "GreeterComponent")];
    program.components.push(Component {
        consumer: None,
        provider: "shop::Paired",
        key: "(A, B)",
    });
    program
}

/// The mistake that the decision reads at the caret of `program`.
fn classify(program: &ProgramCx) -> Option<DetectedMacrolessImpl> {
    program.classify_provider_impl_without_macro(at(CARET.0, CARET.1))
}

/// The mistake of [`by_hand`], with its impl's parameter.
fn mistake() -> DetectedMacrolessImpl {
    DetectedMacrolessImpl {
        mistake: ProviderImplWithoutMacro {
            provider: "Unit".to_owned(),
            provider_trait: "Greeter".to_owned(),
        },
        params: vec!["Context".to_owned()],
    }
}

// Property: an impl of a provider trait that the program wrote for a provider without the marker is
//   the mistake at its type, and at no other place. A marker for another component does not count.
#[test]
fn an_impl_by_hand_is_the_mistake_at_its_type() {
    let mut program = program(&[by_hand()]);
    assert_eq!(classify(&program), Some(mistake()));
    program.markers.push(("shop::Unit", "ReaderComponent"));
    assert_eq!(classify(&program), Some(mistake()));
    let elsewhere = program.classify_provider_impl_without_macro(at(0, 4));
    assert_eq!(elsewhere, None);
    program.markers.push(("shop::Unit", "GreeterComponent"));
    assert_eq!(classify(&program), None);
}

// Property: an impl at the caret that is no mistake is passed, except one whose trait does not
//   resolve or is no provider trait, or that is for a type without a definition, which ends the
//   search.
// Concern: the impls that one macro writes share a place, so the order of the reasons decides
//   whether a later impl there is reported.
// Handled: an impl for which several reasons hold takes the first, in the order of the cases here:
//   the header's macro, the trait, the key, the type, and the marker.
#[test]
fn an_impl_that_is_no_mistake_is_passed_or_ends_the_search() {
    let no_definition = SelfType::<ProgramCx>::NoDefinition;
    let with = |change: &dyn Fn(&mut ImplForType<ProgramCx>)| {
        let mut found = by_hand();
        change(&mut found);
        found
    };
    for (earlier, passes, why) in [
        (
            with(&|found| {
                found.is_header_from_macro = true;
                found.trait_did = None;
            }),
            true,
            "a macro wrote the header, whatever its trait",
        ),
        (
            with(&|found| found.trait_did = None),
            false,
            "the trait does not resolve",
        ),
        (
            with(&|found| found.trait_did = Some("shop::Plain")),
            false,
            "the trait is no provider trait",
        ),
        (
            with(&|found| {
                found.trait_did = Some("shop::Paired");
                found.self_type = no_definition;
            }),
            true,
            "the key is a tuple, whatever the type",
        ),
        (
            with(&|found| found.self_type = no_definition),
            false,
            "the type has no definition",
        ),
        (
            with(&|found| found.self_type = SelfType::<ProgramCx>::Other),
            true,
            "the type is no provider",
        ),
        (
            with(&|found| found.self_type = SelfType::<ProgramCx>::Provider("shop::Marked")),
            true,
            "the provider has its marker",
        ),
    ] {
        assert_eq!(
            classify(&program(std::slice::from_ref(&earlier))),
            None,
            "{why}"
        );
        let found = classify(&program(&[earlier, by_hand()]));
        assert_eq!(found, passes.then(mistake), "{why}, before a mistake");
    }
}
