//! Tests for the decision on an unimported abstract type, over a program given as lists.

use cargo_cgp_undeclared_requirements::{
    ClassifyUnimportedAbstractType as _, DetectedUnimportedAbstractType, EnclosingDefinition as _,
    ItemAround, UnimportedAbstractType,
};

use crate::undeclared_requirements::definition_cx::{
    CALL, IN_METHOD, Kind, PROVIDER_IMPL, ProgramCx, at, context_impl, declares, shop,
};

// Property: a type is reported on the context of a definition alone, by either of its names.
#[test]
fn a_type_is_reported_on_the_context_alone() {
    let expected = DetectedUnimportedAbstractType {
        unimported: UnimportedAbstractType {
            type_name: "Error".to_owned(),
            trait_name: "HasErrorType".to_owned(),
        },
        item: PROVIDER_IMPL,
        trait_did: "cgp::HasErrorType",
        bare_uses: Vec::new(),
    };
    let classify = |caret, qself| shop().classify_unimported_abstract_type(caret, "Error", qself);
    for qself in ["Self", "__Context__"] {
        assert_eq!(classify(IN_METHOD, qself).as_ref(), Some(&expected));
        assert_eq!(classify(at(300, 305), qself), None, "outside the provider");
    }
    for qself in ["Inner", "Context", ""] {
        assert_eq!(classify(IN_METHOD, qself), None, "on `{qself}`");
    }
}

// Property: the postcondition of `bare_uses`: for a use in a trait or in an impl, the bare uses of
//   the same type in it and in each impl that the same macro call wrote, and no other.
// Concern: a program can write an impl of a definition's trait by hand, beside the macro's.
// Handled: the other impls count only when their context parameter is of the same call.
#[test]
fn the_bare_uses_are_those_that_one_import_fixes() {
    let call = at(400, 410);
    let mut program = shop();
    program.traits.push(declares("fns::Load", Kind::Plain, &[]));
    program
        .context_impls
        .push(context_impl("impl Load", 420, call));
    program
        .context_impls
        .push(context_impl("impl Hidden", 520, call));
    program.blanket = vec![
        ("fns::Load", "impl Load by hand"),
        ("fns::Load", "impl Load"),
    ];
    program.around = vec![
        (at(700, 710), ItemAround::<ProgramCx>::Trait("fns::Load")),
        (at(430, 440), ItemAround::<ProgramCx>::Impl("impl Load")),
        (at(140, 180), ItemAround::<ProgramCx>::Impl(PROVIDER_IMPL)),
    ];
    program.bare = vec![
        ("fns::Load", "Error", at(701, 702)),
        ("impl Load", "Error", at(431, 432)),
        ("impl Load", "Failure", at(433, 434)),
        ("impl Hidden", "Error", at(531, 532)),
        ("impl Load by hand", "Error", at(800, 801)),
        (PROVIDER_IMPL, "Error", at(170, 175)),
    ];
    let uses = |caret| {
        let found = program.classify_unimported_abstract_type(caret, "Error", "Self");
        found.expect("the type is not imported").bare_uses
    };
    let of_impls = [at(431, 432), at(531, 532)];
    assert_eq!(uses(at(435, 436)), of_impls);
    let of_trait = [at(701, 702), at(431, 432), at(531, 532)];
    assert_eq!(uses(at(705, 706)), of_trait);
    assert_eq!(uses(IN_METHOD), [at(170, 175)]);
}

// Property: the import has the name that the module around the definition has for the trait, and
//   that of its declaration where the module has none.
#[test]
fn an_import_names_the_trait_as_the_module_does() {
    for (owner, expected) in [
        (PROVIDER_IMPL, "FailsWith"),
        ("another impl", "HasErrorType"),
    ] {
        let mut program = shop();
        program.module_names = vec![(owner, "cgp::HasErrorType", "FailsWith")];
        let found = program.classify_unimported_abstract_type(IN_METHOD, "Error", "Self");
        let found = found.expect("the type is not imported");
        assert_eq!(found.unimported.trait_name, expected, "names of `{owner}`");
    }
}

// Property: for all programs, a type is reported exactly when one trait alone declares an abstract
//   type of its name and takes no parameter.
#[test]
fn one_trait_alone_has_to_declare_the_type() {
    let trait_of = |program: &ProgramCx| {
        let found = program.classify_unimported_abstract_type(IN_METHOD, "Error", "Self");
        found.map(|found| found.trait_did)
    };
    let mut program = shop();
    // Neither a plain trait nor a component with a type beside others is an abstract type's.
    let types = &["Error"];
    program
        .traits
        .insert(0, declares("shop::Plain", Kind::Plain, types));
    program
        .traits
        .push(declares("shop::CanTry", Kind::Consumer, types));
    assert_eq!(trait_of(&program), Some("cgp::HasErrorType"));

    let second = declares("shop::HasErrorType", Kind::AbstractType, types);
    program.traits.push(second);
    assert_eq!(trait_of(&program), None, "two abstract types");

    program.traits[0].kind = Kind::AbstractType;
    program
        .traits
        .retain(|declared| declared.path == "shop::Plain");
    assert_eq!(trait_of(&program), Some("shop::Plain"));
    program.traits[0].params = vec![cargo_cgp_facts::TraitParam {
        name: "'a".to_owned(),
        is_type: false,
    }];
    assert_eq!(trait_of(&program), None, "a parameter of the trait");
    program.traits.clear();
    assert_eq!(trait_of(&program), None, "no trait");
}

// Property: the postcondition of `enclosing_definition`, for each kind of item, and the first
//   definition decides.
#[test]
fn a_definition_is_told_from_an_ordinary_impl_or_trait() {
    let enclosing = |items: &[ItemAround<ProgramCx>]| {
        let mut program = shop();
        program.traits.push(declares("fns::Wave", Kind::Plain, &[]));
        program
            .context_impls
            .push(context_impl("impl Wave", 400, CALL));
        program.blanket = vec![
            ("fns::Wave", "impl Wave by hand"),
            ("fns::Wave", "impl Wave"),
            ("shop::HasName", "impl HasName by hand"),
        ];
        program.around = items.iter().map(|&item| (at(140, 180), item)).collect();
        program.enclosing_definition(IN_METHOD)
    };
    let by_hand = ItemAround::<ProgramCx>::Impl("impl Other");
    let plain = ItemAround::<ProgramCx>::Trait("shop::HasName");
    for (owner, item) in [
        (ItemAround::<ProgramCx>::Impl(PROVIDER_IMPL), PROVIDER_IMPL),
        (
            ItemAround::<ProgramCx>::Trait("shop::CanGreet"),
            "shop::CanGreet",
        ),
        (
            ItemAround::<ProgramCx>::Trait("shop::Greeter"),
            "shop::Greeter",
        ),
        (ItemAround::<ProgramCx>::Trait("fns::Wave"), "fns::Wave"),
    ] {
        assert_eq!(enclosing(&[owner]), Some(item));
        assert_eq!(enclosing(&[by_hand, plain, owner]), Some(item));
        let later = ItemAround::<ProgramCx>::Impl("impl Wave");
        assert_eq!(enclosing(&[owner, later]), Some(item));
    }
    assert_eq!(enclosing(&[by_hand, plain]), None);
    assert_eq!(enclosing(&[]), None);
}
