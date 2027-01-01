//! Tests for the wording of a wiring key or value that does not resolve (`[CGP-E038]`, `[CGP-E040]`
//! to `[CGP-E044]`), of a wrong key in a `type` statement (`[CGP-E063]`), and of a component a
//! provider header derives that does not (`[CGP-E041]`, `[CGP-E070]`).
//!
//! The providers of each mistake's header, note, and help word its rustc-free model, here over
//! hand-built values. `component_import_line` words the line that the import's fix inserts.

use cargo_cgp_plan::{ClassHelper as _, ClassPlanner as _};
use cargo_cgp_wiring_names::{
    CgpImplProviderNotDeclared, ComponentNotImported, ComponentNotInModule, ComponentPrivate,
    ConsumerTraitAsKey, DerivedComponentName, HelpCgpImplProviderNotDeclared,
    HelpComponentNotImported, HelpComponentNotInModule, HelpComponentPrivate,
    HelpConsumerTraitAsKey, HelpDerivedComponentName, HelpKeyNamesNoComponent, HelpMisspelledKey,
    HelpMisspelledTypeName, HelpPathTypeNotDeclared, HelpProviderNotDeclared,
    HelpStatementOnOtherKey, HelpTypeNotImported, KeyNamesNoComponent, MisspelledKey,
    MisspelledTypeName, NamedInStatement, PathTypeNotDeclared, PlanCgpImplProviderNotDeclared,
    PlanComponentNotImported, PlanComponentNotInModule, PlanComponentPrivate,
    PlanConsumerTraitAsKey, PlanDerivedComponentName, PlanKeyNamesNoComponent, PlanMisspelledKey,
    PlanMisspelledTypeName, PlanPathTypeNotDeclared, PlanProviderNotDeclared,
    PlanStatementOnOtherKey, PlanTypeNotImported, ProviderNotDeclared, SimilarShortName,
    StatementOnOtherKey, TypeNotImported, component_import_line,
};

#[test]
fn a_consumer_trait_as_a_key_names_its_component() {
    let name = ConsumerTraitAsKey {
        consumer: "CanGreet".to_owned(),
        component: "GreeterComponent".to_owned(),
    };
    assert_eq!(
        PlanConsumerTraitAsKey::plan_class(&(), &name).header,
        "[CGP-E040] the wiring key `CanGreet` is a consumer trait, but a key names a component",
    );
    assert_eq!(
        HelpConsumerTraitAsKey::class_helps(&(), &name),
        ["name its component instead: `GreeterComponent`"],
    );
}

#[test]
fn a_component_not_in_scope_names_its_import() {
    let name = ComponentNotImported {
        component: "ErrorTypeProviderComponent".to_owned(),
        path: "cgp::core::error::ErrorTypeProviderComponent".to_owned(),
    };
    assert_eq!(
        PlanComponentNotImported::plan_class(&(), &name).header,
        "[CGP-E041] the component `ErrorTypeProviderComponent` is not in scope",
    );
    assert_eq!(
        HelpComponentNotImported::class_helps(&(), &name),
        ["import it with `use cgp::core::error::ErrorTypeProviderComponent;`"],
    );
}

// Property: a name in a `type` statement is stated as an abstract type's: one that needs an import
//   with its `use` line, and one that is misspelled with the similar name.
#[test]
fn a_name_in_a_statement_is_an_abstract_types() {
    let not_imported = TypeNotImported {
        name: "Scalar".to_owned(),
        path: "crate::shop::scalar_type_provider::Scalar".to_owned(),
    };
    assert_eq!(
        PlanTypeNotImported::plan_class(&(), &not_imported).header,
        "[CGP-E041] the abstract type `Scalar` is not in scope",
    );
    assert_eq!(
        HelpTypeNotImported::class_helps(&(), &not_imported),
        ["import it with `use crate::shop::scalar_type_provider::Scalar;`"],
    );
    let misspelled = MisspelledTypeName {
        name: "Scaler".to_owned(),
        similar: "Scalar".to_owned(),
    };
    assert_eq!(
        PlanMisspelledTypeName::plan_class(&(), &misspelled).header,
        "[CGP-E042] the name `Scaler` in a `type` statement names no abstract type",
    );
    assert_eq!(
        HelpMisspelledTypeName::class_helps(&(), &misspelled),
        ["an abstract type with a similar name exists: `Scalar`"],
    );
}

#[test]
fn the_import_line_takes_the_indentation_of_the_line_it_goes_before() {
    assert_eq!(
        component_import_line("crate::components::GreeterComponent", true, "    "),
        "    use crate::components::GreeterComponent;\n",
    );
    assert_eq!(
        component_import_line("cgp::core::error::ErrorTypeProviderComponent", true, ""),
        "use cgp::core::error::ErrorTypeProviderComponent;\n",
    );
}

#[test]
fn the_import_line_leaves_a_blank_line_before_a_module_s_first_item() {
    assert_eq!(
        component_import_line("crate::components::GreeterComponent", false, "\t"),
        "\tuse crate::components::GreeterComponent;\n\n",
    );
}

#[test]
fn a_key_guessed_from_a_trait_names_the_real_component() {
    let name = KeyNamesNoComponent {
        key: "HasScalarTypeComponent".to_owned(),
        consumer: "HasScalarType".to_owned(),
        component: "ScalarTypeProviderComponent".to_owned(),
    };
    assert_eq!(
        PlanKeyNamesNoComponent::plan_class(&(), &name).header,
        "[CGP-E042] the wiring key `HasScalarTypeComponent` names no component",
    );
    assert_eq!(
        HelpKeyNamesNoComponent::class_helps(&(), &name),
        ["name the component of `HasScalarType` instead: `ScalarTypeProviderComponent`"],
    );
}

#[test]
fn a_misspelled_key_names_the_similar_component() {
    let name = MisspelledKey {
        key: "GreeterComponet".to_owned(),
        component: "GreeterComponent".to_owned(),
    };
    assert_eq!(
        PlanMisspelledKey::plan_class(&(), &name).header,
        "[CGP-E042] the wiring key `GreeterComponet` names no component",
    );
    assert_eq!(
        HelpMisspelledKey::class_helps(&(), &name),
        ["a component with a similar name exists: `GreeterComponent`"],
    );
}

#[test]
fn an_undeclared_provider_has_a_help_only_for_a_near_miss() {
    let without = ProviderNotDeclared {
        provider: "GreetHi".to_owned(),
        key: "GreeterComponent".to_owned(),
        near_miss: None,
    };
    assert_eq!(
        PlanProviderNotDeclared::plan_class(&(), &without).header,
        "[CGP-E043] the provider `GreetHi` wired for `GreeterComponent` is not declared",
    );
    assert!(HelpProviderNotDeclared::class_helps(&(), &without).is_empty());
    let with = ProviderNotDeclared {
        provider: "GreetHelo".to_owned(),
        key: "GreeterComponent".to_owned(),
        near_miss: Some("GreetHello".to_owned()),
    };
    assert_eq!(
        HelpProviderNotDeclared::class_helps(&(), &with),
        ["a provider of `GreeterComponent` with a similar name exists: `GreetHello`"],
    );
}

#[test]
fn a_cgp_impl_provider_not_declared_names_the_new_keyword() {
    let name = CgpImplProviderNotDeclared {
        provider: "GreetHello".to_owned(),
    };
    assert_eq!(
        PlanCgpImplProviderNotDeclared::plan_class(&(), &name).header,
        "[CGP-E038] the provider `GreetHello` is not declared",
    );
    assert_eq!(
        HelpCgpImplProviderNotDeclared::class_helps(&(), &name),
        ["declare it with `#[cgp_impl(new GreetHello)]`"],
    );
}

#[test]
fn an_undeclared_path_type_has_a_help_only_for_a_whole_segment() {
    let segment = PathTypeNotDeclared {
        name: "Missing".to_owned(),
        whole_segment: true,
    };
    assert_eq!(
        PlanPathTypeNotDeclared::plan_class(&(), &segment).header,
        "[CGP-E044] the type `Missing` in a wiring path is not declared",
    );
    assert_eq!(
        HelpPathTypeNotDeclared::class_helps(&(), &segment),
        [
            "declare or import the type `Missing`, or write the segment in lowercase to make it a \
             symbol"
        ],
    );
    let nested = PathTypeNotDeclared {
        name: "Missing".to_owned(),
        whole_segment: false,
    };
    assert_eq!(
        PlanPathTypeNotDeclared::plan_class(&(), &nested).header,
        "[CGP-E044] the type `Missing` in a wiring path is not declared",
    );
    assert!(HelpPathTypeNotDeclared::class_helps(&(), &nested).is_empty());
}

#[test]
fn a_header_through_a_module_without_the_component_names_the_defining_module() {
    let name = ComponentNotInModule {
        component: "GreeterComponent".to_owned(),
        module: "crate::facade".to_owned(),
        trait_path: "crate::components::Greeter".to_owned(),
    };
    assert_eq!(
        PlanComponentNotInModule::plan_class(&(), &name).header,
        "[CGP-E041] the component `GreeterComponent` is not in module `crate::facade`",
    );
    assert_eq!(
        PlanComponentNotInModule::plan_class(&(), &name).notes,
        [
            "the header names its provider trait through `crate::facade`, so the macro names the \
             trait's component through that module too"
        ],
    );
    assert_eq!(
        HelpComponentNotInModule::class_helps(&(), &name),
        [
            "name the trait as `crate::components::Greeter`, through the module that defines its \
             component, or re-export `GreeterComponent` from `crate::facade` beside the trait"
        ],
    );
}

// Property: the header names the component and its crate, and the help exports it from there beside
//   the trait.
#[test]
fn a_private_component_names_the_crate_that_can_export_it() {
    let name = ComponentPrivate {
        component: "GreeterComponent".to_owned(),
        crate_name: "shop".to_owned(),
        exported_trait: "Greeter".to_owned(),
    };
    assert_eq!(
        PlanComponentPrivate::plan_class(&(), &name).header,
        "[CGP-E041] the component `GreeterComponent` is private in `shop`",
    );
    assert_eq!(
        HelpComponentPrivate::class_helps(&(), &name),
        ["export `GreeterComponent` from `shop` beside the trait `Greeter`"],
    );
}

#[test]
fn a_renamed_import_names_the_real_component_in_the_attribute() {
    let name = DerivedComponentName {
        derived: "GComponent".to_owned(),
        written: "G".to_owned(),
        provider_trait: "Greeter".to_owned(),
        component: "GreeterComponent".to_owned(),
        attribute: Some("#[cgp_impl(new GreetHello: GreeterComponent)]".to_owned()),
        imports_component: true,
    };
    assert_eq!(
        PlanDerivedComponentName::plan_class(&(), &name).header,
        "[CGP-E070] the header derives the component `GComponent` from the trait name `G`, but the \
         component of `Greeter` is `GreeterComponent`",
    );
    assert_eq!(
        PlanDerivedComponentName::plan_class(&(), &name).notes,
        [
            "`G` imports `Greeter` under another name, so the import of `GreeterComponent` reads \
             as unused while the header names `G`"
        ],
    );
    assert_eq!(
        HelpDerivedComponentName::class_helps(&(), &name),
        ["name the component in the attribute: `#[cgp_impl(new GreetHello: GreeterComponent)]`"],
    );
}

#[test]
fn a_renamed_key_names_the_attribute_form_without_a_note() {
    let name = DerivedComponentName {
        derived: "AreaCalculatorComponent".to_owned(),
        written: "AreaCalculator".to_owned(),
        provider_trait: "AreaCalculator".to_owned(),
        component: "AreaComponent".to_owned(),
        attribute: Some("#[cgp_impl(new UnitArea: AreaComponent)]".to_owned()),
        imports_component: true,
    };
    assert!(
        PlanDerivedComponentName::plan_class(&(), &name)
            .notes
            .is_empty()
    );
    assert_eq!(
        HelpDerivedComponentName::class_helps(&(), &name),
        ["name the component in the attribute: `#[cgp_impl(new UnitArea: AreaComponent)]`"],
    );
}

#[test]
fn a_renamed_import_without_the_component_s_import_has_no_note() {
    let name = DerivedComponentName {
        derived: "GComponent".to_owned(),
        written: "G".to_owned(),
        provider_trait: "Greeter".to_owned(),
        component: "GreeterComponent".to_owned(),
        attribute: Some(
            "#[cgp_impl(new GreetHello: crate::components::GreeterComponent)]".to_owned(),
        ),
        imports_component: false,
    };
    assert!(
        PlanDerivedComponentName::plan_class(&(), &name)
            .notes
            .is_empty()
    );
}

// Property: a header whose component the program cannot name gets no help, and keeps the header of
//   one whose component it can name.
#[test]
fn a_derived_name_of_a_component_that_cannot_be_named_has_no_help() {
    let nameable = DerivedComponentName {
        derived: "GreeterComponent".to_owned(),
        written: "Greeter".to_owned(),
        provider_trait: "Greeter".to_owned(),
        component: "shop::GreeterComponent".to_owned(),
        attribute: Some("#[cgp_impl(new GreetHello: shop::GreeterComponent)]".to_owned()),
        imports_component: false,
    };
    let unnameable = DerivedComponentName {
        attribute: None,
        ..nameable.clone()
    };
    assert_eq!(
        HelpDerivedComponentName::class_helps(&(), &nameable).len(),
        1
    );
    assert!(HelpDerivedComponentName::class_helps(&(), &unnameable).is_empty());
    assert_eq!(
        PlanDerivedComponentName::plan_class(&(), &unnameable),
        PlanDerivedComponentName::plan_class(&(), &nameable),
    );
}

// Property: the header of a statement on a wrong key says what the key names, in the approved words
//   of each form.
#[test]
fn a_statement_on_a_wrong_key_says_what_it_names() {
    let header = |named| {
        let mistake = StatementOnOtherKey {
            named,
            keys: Vec::new(),
        };
        assert!(HelpStatementOnOtherKey::class_helps(&(), &mistake).is_empty());
        PlanStatementOnOtherKey::plan_class(&(), &mistake).header
    };
    assert_eq!(
        header(NamedInStatement::Type("std::fmt::Error".to_owned())),
        "[CGP-E063] `std::fmt::Error` is not the key of an abstract type, but a `type` statement \
         binds one",
    );
    assert_eq!(
        header(NamedInStatement::Component {
            component: "GreeterComponent".to_owned(),
            consumer: "CanGreet".to_owned(),
        }),
        "[CGP-E063] `GreeterComponent` is the component of `CanGreet`, which is not an abstract \
         type",
    );
    assert_eq!(
        header(NamedInStatement::Trait("Error".to_owned())),
        "[CGP-E063] `Error` is a trait, but a `type` statement binds the key of an abstract type",
    );
}

// Property: one key of the written name is offered alone, and several in one help.
#[test]
fn a_statement_on_a_wrong_key_offers_the_keys_of_the_name() {
    let key = |consumer: &str, path: &str| SimilarShortName {
        consumer: consumer.to_owned(),
        path: path.to_owned(),
    };
    let helps = |keys| {
        let named = NamedInStatement::Type("Unit".to_owned());
        HelpStatementOnOtherKey::class_helps(&(), &StatementOnOtherKey { named, keys })
    };
    let first = key("HasUnitType", "crate::unit_type_provider::Unit");
    let second = key("HasUnitType", "crate::prices::unit_type_provider::Unit");
    assert_eq!(
        helps(vec![first.clone()]),
        ["name the key of `HasUnitType` instead: `crate::unit_type_provider::Unit`"],
    );
    assert_eq!(
        helps(vec![first, second]),
        [
            "name one of these keys instead: `crate::unit_type_provider::Unit` of `HasUnitType`, \
             `crate::prices::unit_type_provider::Unit` of `HasUnitType`"
        ],
    );
}
