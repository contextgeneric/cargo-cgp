//! Tests for the decision on a `#[cgp_impl]` that names the wrong trait, over a program given as
//! lists.

use cargo_cgp_trait_misuse::{
    ArgumentKind, BoundedType, CgpImplMisuse, ConsumerTraitInProviderBound,
    ConsumerTraitInProviderImpl, DetectCgpImplMisuses as _, DetectedCgpImplMisuse,
    NonCgpTraitInCgpImpl, SelfType, WrittenTrait,
};

use crate::trait_misuse::misuse_cx::{
    CALL, IMPL, ProgramCx, UNIT_IMPL, at, bound, provider_impl, shop, written,
};

/// The mistakes of a program whose one impl has `header` and `bounds`, each bound as its type and
/// its trait.
fn mistakes(
    header: WrittenTrait<ProgramCx>,
    bounds: Vec<(BoundedType, WrittenTrait<ProgramCx>)>,
) -> Vec<DetectedCgpImplMisuse> {
    let bounds = bounds.into_iter().map(|(on, by)| bound(on, by)).collect();
    let mut program = shop();
    program.context_impls = vec![provider_impl(header, bounds)];
    program.detect_cgp_impl_misuses()
}

/// The bound of an inner provider by the consumer trait `CanGreet`, as `#[use_provider]` writes it.
fn misused_bound() -> (BoundedType, WrittenTrait<ProgramCx>) {
    let context = [(ArgumentKind::Context, "")];
    let by = written("shop::CanGreet", at(150, 158), &context);
    (BoundedType::Param, by)
}

/// The mistake of a bound that names `CanGreet`.
fn bound_mistake() -> CgpImplMisuse {
    CgpImplMisuse::ConsumerTraitInProviderBound(ConsumerTraitInProviderBound {
        consumer: "CanGreet".to_owned(),
        provider: "Greeter".to_owned(),
        arguments: Vec::new(),
    })
}

// Property: a header that names a consumer trait is told the provider trait of its component, with
//   the arguments that the program wrote. A trait of no component is told by its name, and a
//   provider trait is no mistake.
#[test]
fn a_header_is_told_by_what_its_trait_is() {
    let name = at(105, 112);
    let arguments = [
        (ArgumentKind::Lifetime, "'a"),
        (ArgumentKind::Context, ""),
        (ArgumentKind::Type, "Text"),
    ];
    let consumer = CgpImplMisuse::ConsumerTraitInProviderImpl(ConsumerTraitInProviderImpl {
        consumer: "CanRead".to_owned(),
        provider: "Reader".to_owned(),
        arguments: vec!["'a".to_owned(), "Text".to_owned()],
    });
    let ordinary = CgpImplMisuse::NonCgpTraitInCgpImpl(NonCgpTraitInCgpImpl {
        trait_name: "Plain".to_owned(),
    });
    for (trait_did, expected) in [
        ("shop::CanRead", Some(consumer)),
        ("shop::Plain", Some(ordinary)),
        ("shop::Reader", None),
    ] {
        let found = mistakes(written(trait_did, name, &arguments), vec![]);
        let misuses: Vec<_> = found.into_iter().map(|found| found.misuse).collect();
        assert_eq!(misuses, Vec::from_iter(expected), "`{trait_did}`");
    }
}

// Property: both traits of a component have the names of the module around their impl, in a header
//   and in a bound, each on its own. One that the module has no name for, and a trait of no
//   component, keep that of the declaration.
#[test]
fn a_mistake_names_the_traits_as_the_module_of_its_impl() {
    let mut program = shop();
    let header = |trait_did| written(trait_did, at(105, 113), &[]);
    let (on, by) = misused_bound();
    program.context_impls = vec![
        provider_impl(header("shop::CanGreet"), vec![bound(on, by)]),
        provider_impl(header("shop::Plain"), vec![]),
    ];
    program.module_names = vec![
        ("another impl", "shop::CanGreet", "Wrong"),
        (UNIT_IMPL, "shop::Plain", "Renamed"),
    ];
    for (trait_did, name) in [
        ("shop::CanGreet", "Greets"),
        ("shop::Greeter", "GreetProvider"),
    ] {
        program.module_names.push((UNIT_IMPL, trait_did, name));
        let consumer = "Greets".to_owned();
        let provider = match trait_did {
            "shop::Greeter" => "GreetProvider",
            _ => "Greeter",
        };
        let found = program.detect_cgp_impl_misuses();
        let misuses: Vec<_> = found.into_iter().map(|found| found.misuse).collect();
        assert_eq!(
            misuses,
            [
                CgpImplMisuse::ConsumerTraitInProviderImpl(ConsumerTraitInProviderImpl {
                    consumer: consumer.clone(),
                    provider: provider.to_owned(),
                    arguments: Vec::new(),
                }),
                CgpImplMisuse::ConsumerTraitInProviderBound(ConsumerTraitInProviderBound {
                    consumer,
                    provider: provider.to_owned(),
                    arguments: Vec::new(),
                }),
                CgpImplMisuse::NonCgpTraitInCgpImpl(NonCgpTraitInCgpImpl {
                    trait_name: "Plain".to_owned(),
                }),
            ]
        );
    }
}

// Property: a mistake holds the places of the misused name, of the impl, and of the macro's call.
//   The header's mistake comes before those of the bounds, which come in
//   the written order.
#[test]
fn each_mistake_of_an_impl_stands_at_its_own_name() {
    let header = written("shop::CanGreet", at(105, 113), &[]);
    let later = (
        BoundedType::Param,
        written(
            "shop::CanGreet",
            at(170, 178),
            &[(ArgumentKind::Context, "")],
        ),
    );
    let found = mistakes(header, vec![misused_bound(), later]);
    let names: Vec<_> = found.iter().map(|found| found.trait_name).collect();
    assert_eq!(
        names,
        [at(105, 113), at(150, 158), at(170, 178)].map(|place| place.range)
    );
    for mistake in &found {
        assert_eq!(mistake.impl_block, IMPL.range);
        assert_eq!(mistake.macro_call, CALL.range);
    }
    let correct = written("shop::Greeter", at(105, 112), &[]);
    let [only] = &mistakes(correct, vec![misused_bound()])[..] else {
        panic!("the bound is the one mistake");
    };
    assert_eq!(only.misuse, bound_mistake());
}

// Property: an impl has a mistake exactly when it is for a struct, an enum, or a union, its trait
//   resolves, and the program wrote the trait's name. A mistake in a bound needs the same.
// Concern: CGP's macros give their own blanket impls the context parameter too, and one that names
//   a consumer trait would read as a provider's.
// Handled: such an impl is for a type parameter.
#[test]
fn only_an_impl_that_the_program_wrote_for_a_provider_counts() {
    for (self_type, is_provider) in [
        (SelfType::<ProgramCx>::Provider("shop::Unit"), true),
        (SelfType::<ProgramCx>::NoDefinition, false),
        (SelfType::<ProgramCx>::Other, false),
    ] {
        for resolves in [true, false] {
            for is_header_written in [true, false] {
                let header = written("shop::CanGreet", at(105, 113), &[]);
                let (on, by) = misused_bound();
                let mut found = provider_impl(header, vec![bound(on, by)]);
                found.self_type = self_type;
                found.is_header_written = is_header_written;
                if !resolves {
                    found.header = None;
                }
                let mut program = shop();
                program.context_impls = vec![found];
                let expected = if is_provider && resolves && is_header_written {
                    2
                } else {
                    0
                };
                assert_eq!(
                    program.detect_cgp_impl_misuses().len(),
                    expected,
                    "{self_type:?}, resolves: {resolves}, written: {is_header_written}"
                );
            }
        }
    }
}

// Property: a bound is a mistake exactly when it is on a type parameter, by a consumer trait, whose
//   first argument after any lifetimes is the context.
// Concern: `#[uses]` bounds the context by a consumer trait, and a program can bound a parameter by
//   one with arguments of its own.
// Handled: the first is on the context, and the second does not give the context first.
#[test]
fn only_a_bound_of_the_attributes_shape_is_a_mistake() {
    let kinds = [
        None,
        Some(ArgumentKind::Context),
        Some(ArgumentKind::Type),
        Some(ArgumentKind::Other),
        Some(ArgumentKind::AssociatedItem),
    ];
    let bounded = [BoundedType::Param, BoundedType::Context, BoundedType::Other];
    let traits = [
        ("shop::CanGreet", true),
        ("shop::Greeter", false),
        ("shop::Plain", false),
    ];
    for on in bounded {
        for (trait_did, is_consumer) in traits {
            for lifetimes in 0..3 {
                for first in kinds {
                    for second in kinds {
                        let mut arguments = vec![(ArgumentKind::Lifetime, "'a"); lifetimes];
                        arguments.extend(first.map(|kind| (kind, "First")));
                        arguments.extend(first.and(second).map(|kind| (kind, "Second")));
                        let by = written(trait_did, at(150, 158), &arguments);
                        let header = written("shop::Greeter", at(105, 112), &[]);
                        let expected = on == BoundedType::Param
                            && is_consumer
                            && first == Some(ArgumentKind::Context);
                        assert_eq!(
                            mistakes(header, vec![(on, by)]).len(),
                            usize::from(expected),
                            "{on:?} by `{trait_did}` with {arguments:?}"
                        );
                    }
                }
            }
        }
    }
}

// Property: a mistake lists the arguments and the associated items as the program wrote them, apart
//   from the context, and none at all when the text of one is not at hand.
#[test]
fn a_trait_whose_argument_cannot_be_read_is_named_bare() {
    let name = at(105, 112);
    let arguments = [
        (ArgumentKind::Context, ""),
        (ArgumentKind::Type, "Text"),
        (ArgumentKind::Other, "3"),
        (ArgumentKind::AssociatedItem, "Item = u8"),
    ];
    let listed = |header: WrittenTrait<ProgramCx>| {
        let found = mistakes(header, vec![]).remove(0).misuse;
        let CgpImplMisuse::ConsumerTraitInProviderImpl(misuse) = found else {
            panic!("the header names a consumer trait");
        };
        misuse.arguments
    };
    let mut header = written("shop::CanRead", name, &arguments);
    assert_eq!(listed(header.clone()), ["Text", "3", "Item = u8"]);
    header.arguments[2].span.text = None;
    assert_eq!(listed(header), [""; 0]);
}
