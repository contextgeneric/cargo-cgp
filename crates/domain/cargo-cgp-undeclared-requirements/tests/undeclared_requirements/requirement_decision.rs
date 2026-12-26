//! Tests for the decision on a component's requirement, over a program given as lists.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::TraitParam;
use cargo_cgp_undeclared_requirements::{
    ClassifyUndeclaredRequirement as _, DetectedUndeclaredRequirement, UnmetRequirement,
};

use crate::undeclared_requirements::definition_cx::{
    CALL, Change, IN_METHOD, PROVIDER_IMPL, ProgramCx, at, context_impl, header, requires, shop,
};

/// The header of the test provider, outside its method.
const HEADER: ByteRange = ByteRange { lo: 105, hi: 112 };

/// The program [`shop`] after `change`.
fn with(change: Change) -> ProgramCx {
    let mut program = shop();
    change(&mut program);
    program
}

/// The requirement that the bound `bound` by `trait_did` leaves, with the type it imports.
fn unmet(
    trait_did: &'static str,
    bound: &str,
    type_name: Option<&str>,
) -> UnmetRequirement<&'static str> {
    UnmetRequirement {
        trait_did,
        bound: bound.to_owned(),
        type_name: type_name.map(str::to_owned),
    }
}

// Property: the postcondition of `classify_undeclared_requirement` on the provider's places: it is
//   found from its header, from a signature, and from the call of its macro, and not from the body
//   of a method or from elsewhere.
#[test]
fn a_provider_is_found_outside_the_bodies_of_its_methods() {
    let expected = DetectedUndeclaredRequirement {
        provider_trait: "Greeter".to_owned(),
        provider: "GreetHello".to_owned(),
        impl_did: PROVIDER_IMPL,
        impl_range: at(100, 200),
        requirements: vec![
            unmet("shop::HasName", "HasName", None),
            unmet("cgp::HasErrorType", "HasErrorType", Some("Error")),
        ],
    };
    for caret in [HEADER, at(100, 200), at(142, 148), CALL, at(90, 99)] {
        let detected = shop().classify_undeclared_requirement(caret);
        assert_eq!(detected.as_ref(), Some(&expected), "at {caret:?}");
    }
    for caret in [IN_METHOD, at(150, 180), at(95, 99), at(195, 205), at(0, 5)] {
        let detected = shop().classify_undeclared_requirement(caret);
        assert_eq!(detected, None, "at {caret:?}");
    }
}

// Property: an impl that is no provider's is passed, and the first provider at the caret decides.
// Concern: a provider without an unmet requirement could pass the search on to the next impl.
// Handled: the search ends at the first provider, whose list is then empty.
#[test]
fn the_first_provider_at_the_caret_decides() {
    let no_providers = [
        (
            "a trait of no component",
            header("shop::CanGreet", "GreetHello", Some("?Context")),
        ),
        (
            "the impl that delegates",
            header("shop::Greeter", "?Provider", Some("?Context")),
        ),
        (
            "a context of the program",
            header("shop::Greeter", "GreetHello", Some("App")),
        ),
        ("no context", header("shop::Greeter", "GreetHello", None)),
    ];
    for (why, passed) in no_providers {
        let mut program = shop();
        program.context_impls = vec![context_impl("impl First", 100, CALL)];
        program.headers.push(("impl First", passed));
        let found = program.classify_undeclared_requirement(HEADER);
        assert_eq!(found, None, "{why}");
        program
            .context_impls
            .push(context_impl(PROVIDER_IMPL, 100, CALL));
        let found = program.classify_undeclared_requirement(HEADER);
        assert_eq!(
            found.map(|found| found.impl_did),
            Some(PROVIDER_IMPL),
            "{why}"
        );
    }
    let mut program = shop();
    let satisfied = header("shop::Greeter", "GreetFirst", Some("?Context"));
    program.headers.push(("impl First", satisfied));
    program
        .context_impls
        .insert(0, context_impl("impl First", 100, CALL));
    assert_eq!(program.classify_undeclared_requirement(HEADER), None);
}

// Property: for all requirements of a trait, the answer holds those on the context that do not hold
//   under the impl's declarations, in the order of the trait, and nothing is left when none is.
#[test]
fn only_an_unmet_bound_on_the_context_is_a_requirement() {
    let names = |program: ProgramCx| -> Vec<String> {
        let found = program.classify_undeclared_requirement(HEADER);
        let requirements = found.map_or(Vec::new(), |found| found.requirements);
        requirements.into_iter().map(|unmet| unmet.bound).collect()
    };
    let declared = with(|program| {
        program.declared = vec![(PROVIDER_IMPL, ("HasName", "?Context"))];
    });
    assert_eq!(names(declared), ["HasErrorType"]);
    let declared_elsewhere = with(|program| {
        program.declared = vec![("impl Other", ("HasName", "?Context"))];
    });
    assert_eq!(names(declared_elsewhere), ["HasName", "HasErrorType"]);
    let on_another_type = with(|program| program.required[0].1.bounded = "?Item");
    assert_eq!(names(on_another_type), ["HasErrorType"]);
    let all_declared = with(|program| {
        program.declared = vec![
            (PROVIDER_IMPL, ("HasName", "?Context")),
            (PROVIDER_IMPL, ("HasErrorType", "?Context")),
        ];
    });
    assert_eq!(all_declared.classify_undeclared_requirement(HEADER), None);
}

// Property: the provider trait and each requirement have the name that the module around the impl
//   has for the trait, with the arguments of the bound, and any other name where it has none.
#[test]
fn a_requirement_has_the_name_that_the_module_gives_it() {
    let mut program = shop();
    let compares = requires("shop::CanCompare", "CanCompare<?Context>", "?Context");
    program.required = vec![(PROVIDER_IMPL, compares), program.required[1]];
    program.module_names = vec![
        (PROVIDER_IMPL, "shop::Greeter", "GreetProvider"),
        (PROVIDER_IMPL, "shop::CanCompare", "Compares"),
        ("another impl", "cgp::HasErrorType", "FailsWith"),
    ];
    let found = program.classify_undeclared_requirement(HEADER);
    let found = found.expect("two requirements are unmet");
    assert_eq!(found.provider_trait, "GreetProvider");
    assert_eq!(
        found.requirements,
        [
            unmet("shop::CanCompare", "Compares<Self>", None),
            unmet("cgp::HasErrorType", "HasErrorType", Some("Error")),
        ]
    );
}

// Property: the message names the provider with its arguments and each bound with the context as
//   `Self`. A bound has a type to import exactly when its trait is an abstract type's without a
//   parameter of its own.
#[test]
fn a_requirement_says_whether_an_import_declares_it() {
    let mut program = shop();
    program.headers[0].1.self_type = "GreetWith<?Inner>";
    let compares = requires("shop::CanCompare", "CanCompare<?Context>", "?Context");
    program.required = vec![(PROVIDER_IMPL, compares), program.required[1]];
    program
        .trait_at("cgp::HasErrorType")
        .params
        .push(TraitParam {
            name: "Tag".to_owned(),
            is_type: true,
        });
    let found = program
        .classify_undeclared_requirement(HEADER)
        .expect("two requirements are unmet");
    assert_eq!(found.provider, "GreetWith<Inner>");
    assert_eq!(
        found.requirements,
        [
            unmet("shop::CanCompare", "CanCompare<Self>", None),
            unmet("cgp::HasErrorType", "HasErrorType", None),
        ]
    );
}
