//! Tests for the decision on a provider trait in `#[uses]`, over a program given as lists.

use cargo_cgp_trait_misuse::{
    ArgumentKind, BoundedType, ClassifyProviderTraitInUses as _, ProviderTraitInUses, SelfType,
    WrittenBound,
};

use crate::trait_misuse::misuse_cx::{
    At, Component, ProgramCx, UNIT_IMPL, at, bound, provider_impl, shop, written,
};

/// The caret, on the name of the misused trait.
const CARET: (u32, u32) = (150, 157);

/// The bound of the context by `trait_did` without arguments, at `name`.
fn on_context(trait_did: &'static str, name: At) -> WrittenBound<ProgramCx> {
    bound(BoundedType::Context, written(trait_did, name, &[]))
}

/// The bound that `#[uses(Greeter)]` writes, at the caret.
fn misused() -> WrittenBound<ProgramCx> {
    on_context("shop::Greeter", at(CARET.0, CARET.1))
}

/// The mistake at the caret of a program with one impl of `header` for each of `impls`, which are
/// the bounds of each.
fn classify(
    header: &'static str,
    impls: &[Vec<WrittenBound<ProgramCx>>],
) -> Option<ProviderTraitInUses> {
    let mut program = shop();
    program.components.push(Component {
        consumer: None,
        provider: "shop::Alone",
        key: "AloneComponent",
    });
    let header = written(header, at(105, 112), &[]);
    let impls = impls
        .iter()
        .map(|bounds| provider_impl(header.clone(), bounds.clone()));
    program.context_impls = impls.collect();
    program.classify_provider_trait_in_uses(at(CARET.0, CARET.1))
}

/// The mistake of [`misused`].
fn mistake() -> ProviderTraitInUses {
    ProviderTraitInUses {
        provider: "Greeter".to_owned(),
        consumer: "CanGreet".to_owned(),
        arguments: Vec::new(),
    }
}

// Property: both traits have the names of the module around the impl with the dependency.
#[test]
fn a_misused_dependency_is_named_as_in_its_module() {
    let mut program = shop();
    let header = written("shop::Plain", at(105, 112), &[]);
    program.context_impls = vec![provider_impl(header, vec![misused()])];
    program.module_names = vec![
        ("another impl", "shop::Greeter", "Wrong"),
        (UNIT_IMPL, "shop::Greeter", "GreetProvider"),
        (UNIT_IMPL, "shop::CanGreet", "Greets"),
    ];
    let found = program.classify_provider_trait_in_uses(at(CARET.0, CARET.1));
    let expected = ProviderTraitInUses {
        provider: "GreetProvider".to_owned(),
        consumer: "Greets".to_owned(),
        ..mistake()
    };
    assert_eq!(found, Some(expected));
}

// Property: a provider trait is taken exactly when none of its type arguments is written, or all
//   but one. Lifetimes, constants, and associated items do not count, and the context counts as a
//   type.
// Concern: a wrong number of arguments of the program's own is reported with the same error.
// Handled: any other count is left.
#[test]
fn a_provider_trait_is_taken_without_its_context_alone() {
    for type_params in 1..5_usize {
        for types in 0..6_usize {
            for others in 0..8_u32 {
                let mut arguments = vec![(ArgumentKind::Type, "u8"); types];
                for (bit, kind) in [
                    ArgumentKind::Lifetime,
                    ArgumentKind::Other,
                    ArgumentKind::AssociatedItem,
                ]
                .into_iter()
                .enumerate()
                {
                    if others & (1 << bit) != 0 {
                        arguments.push((kind, "other"));
                    }
                }
                let mut program = shop();
                program.type_params = vec![("shop::Greeter", type_params)];
                let by = written("shop::Greeter", at(CARET.0, CARET.1), &arguments);
                let bounds = vec![bound(BoundedType::Context, by)];
                let header = written("shop::Reader", at(105, 112), &[]);
                program.context_impls = vec![provider_impl(header, bounds)];
                let found = program.classify_provider_trait_in_uses(at(CARET.0, CARET.1));
                let missing = type_params.checked_sub(types);
                let expected = types == 0 || missing == Some(1);
                assert_eq!(
                    found.is_some(),
                    expected,
                    "{types} types of {type_params}, others: {others:03b}"
                );
            }
        }
    }
    let full = written(
        "shop::Greeter",
        at(CARET.0, CARET.1),
        &[(ArgumentKind::Context, "")],
    );
    let full = bound(BoundedType::Context, full);
    assert_eq!(classify("shop::Reader", &[vec![full]]), None);
}

// Property: a bound that is no mistake is passed, in the same impl and in an earlier one: one on
//   another type, one at another place, one by a trait that is no provider trait, and one with
//   another count of arguments.
#[test]
fn a_bound_that_is_no_mistake_is_passed() {
    let caret = at(CARET.0, CARET.1);
    let two = [(ArgumentKind::Type, "u8"); 2];
    for (earlier, why) in [
        (
            bound(BoundedType::Param, written("shop::Reader", caret, &[])),
            "on a parameter",
        ),
        (
            bound(BoundedType::Other, written("shop::Reader", caret, &[])),
            "on another type",
        ),
        (on_context("shop::Reader", at(140, 150)), "beside the caret"),
        (on_context("shop::CanRead", caret), "a consumer trait"),
        (on_context("shop::Plain", caret), "an ordinary trait"),
        (
            bound(BoundedType::Context, written("shop::Reader", caret, &two)),
            "every argument is written",
        ),
    ] {
        let alone = classify("shop::Reader", &[vec![earlier.clone()]]);
        assert_eq!(alone, None, "{why}");
        let same = classify("shop::Reader", &[vec![earlier.clone(), misused()]]);
        assert_eq!(same, Some(mistake()), "{why}, in the same impl");
        let later = classify("shop::Reader", &[vec![earlier], vec![misused()]]);
        assert_eq!(later, Some(mistake()), "{why}, in an earlier impl");
    }
}

// Property: a provider trait whose consumer trait is not found ends the search. That holds for one
//   without a consumer trait, and for one whose consumer trait the impl itself implements.
// Concern: the compiler reports the error while it works out the impl, and to read the impl's own
//   trait then would be a cycle.
// Handled: the search leaves out the trait of the impl's header.
#[test]
fn a_provider_trait_without_a_consumer_trait_ends_the_search() {
    let caret = at(CARET.0, CARET.1);
    let alone = on_context("shop::Alone", caret);
    assert_eq!(classify("shop::Reader", &[vec![alone, misused()]]), None);
    let twice = [vec![misused(), on_context("shop::Reader", caret)]];
    assert_eq!(classify("shop::CanGreet", &twice), None);
}

// Property: the mistake lists the arguments that the program wrote, and it is found in an impl for
//   any type and without a header that resolves.
#[test]
fn a_generic_provider_trait_keeps_its_arguments() {
    let arguments = [(ArgumentKind::Lifetime, "'a"), (ArgumentKind::Type, "Text")];
    let by = written("shop::Reader", at(CARET.0, CARET.1), &arguments);
    let header = written("shop::Greeter", at(105, 112), &[]);
    let mut found = provider_impl(header, vec![bound(BoundedType::Context, by)]);
    found.header = None;
    found.is_header_written = false;
    found.self_type = SelfType::<ProgramCx>::Other;
    let mut program = shop();
    program.context_impls = vec![found];
    assert_eq!(
        program.classify_provider_trait_in_uses(at(152, 153)),
        Some(ProviderTraitInUses {
            provider: "Reader".to_owned(),
            consumer: "CanRead".to_owned(),
            arguments: vec!["'a".to_owned(), "Text".to_owned()],
        }),
    );
}
