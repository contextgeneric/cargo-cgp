//! Tests for the decision on an unimported abstract type, over a program given as lists.

use cargo_cgp_undeclared_requirements::{
    ClassifyUnimportedAbstractType as _, DetectedUnimportedAbstractType, EnclosingDefinition as _,
    MethodOwner, UnimportedAbstractType,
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
    };
    let classify = |caret, qself| shop().classify_unimported_abstract_type(caret, "Error", qself);
    for qself in ["Self", "__Context__"] {
        assert_eq!(classify(IN_METHOD, qself).as_ref(), Some(&expected));
        assert_eq!(classify(at(300, 305), qself), None, "outside a method");
    }
    for qself in ["Inner", "Context", ""] {
        assert_eq!(classify(IN_METHOD, qself), None, "on `{qself}`");
    }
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
        .insert(0, declares("shop::Plain", Kind::Plain, 60, types));
    program
        .traits
        .push(declares("shop::CanTry", Kind::Consumer, 70, types));
    assert_eq!(trait_of(&program), Some("cgp::HasErrorType"));

    let second = declares("shop::HasErrorType", Kind::AbstractType, 80, types);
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

// Property: the postcondition of `enclosing_definition`, for each kind of owner, and the first
//   definition decides.
#[test]
fn a_definition_is_told_from_an_ordinary_impl_or_trait() {
    let enclosing = |owners: &[MethodOwner<ProgramCx>]| {
        let mut program = shop();
        program
            .traits
            .push(declares("fns::Wave", Kind::Plain, 60, &[]));
        program
            .context_impls
            .push(context_impl("impl Wave", 400, CALL));
        program.blanket = vec![
            ("fns::Wave", "impl Wave by hand"),
            ("fns::Wave", "impl Wave"),
            ("shop::HasName", "impl HasName by hand"),
        ];
        program.methods = owners.iter().map(|&owner| (at(140, 180), owner)).collect();
        program.enclosing_definition(IN_METHOD)
    };
    let by_hand = MethodOwner::<ProgramCx>::Impl("impl Other");
    let plain = MethodOwner::<ProgramCx>::Trait("shop::HasName");
    for (owner, item) in [
        (MethodOwner::<ProgramCx>::Impl(PROVIDER_IMPL), PROVIDER_IMPL),
        (
            MethodOwner::<ProgramCx>::Trait("shop::CanGreet"),
            "shop::CanGreet",
        ),
        (
            MethodOwner::<ProgramCx>::Trait("shop::Greeter"),
            "shop::Greeter",
        ),
        (MethodOwner::<ProgramCx>::Trait("fns::Wave"), "fns::Wave"),
    ] {
        assert_eq!(enclosing(&[owner]), Some(item));
        assert_eq!(enclosing(&[by_hand, plain, owner]), Some(item));
        let later = MethodOwner::<ProgramCx>::Impl("impl Wave");
        assert_eq!(enclosing(&[owner, later]), Some(item));
    }
    assert_eq!(enclosing(&[by_hand, plain]), None);
    assert_eq!(enclosing(&[]), None);
}
