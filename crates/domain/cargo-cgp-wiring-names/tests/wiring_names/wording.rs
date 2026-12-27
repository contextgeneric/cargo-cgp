//! Tests for the wording of a wiring key or value that does not resolve (`[CGP-E038]`,
//! `[CGP-E040]` to `[CGP-E044]`), and of a component a provider header derives that does not
//! (`[CGP-E041]`, `[CGP-E070]`).
//!
//! Each mistake's header, note, and help are pure functions over its rustc-free model, driven here
//! over hand-built values; `derived_component_name_fix_message` words the fix that replaces a help,
//! and `component_import_line` the line the import's fix inserts.

use cargo_cgp_wiring_names::{
    CgpImplProviderNotDeclared, ComponentNotImported, ComponentNotInModule, ComponentPrivate,
    ConsumerTraitAsKey, DerivedComponentName, KeyNamesNoComponent, PathTypeNotDeclared,
    ProviderNotDeclared, cgp_impl_provider_not_declared_help, component_import_line,
    component_not_imported_help, component_not_in_module_help, component_not_in_module_note,
    component_private_help, consumer_trait_as_key_help, derived_component_name_fix_message,
    derived_component_name_help, derived_component_name_note, key_names_no_component_help,
    path_type_not_declared_help, plan_cgp_impl_provider_not_declared, plan_component_not_imported,
    plan_component_not_in_module, plan_component_private, plan_consumer_trait_as_key,
    plan_derived_component_name, plan_key_names_no_component, plan_path_type_not_declared,
    plan_provider_not_declared, provider_not_declared_help,
};

#[test]
fn a_consumer_trait_as_a_key_names_its_component() {
    let name = ConsumerTraitAsKey {
        consumer: "CanGreet".to_owned(),
        component: "GreeterComponent".to_owned(),
    };
    assert_eq!(
        plan_consumer_trait_as_key(&name),
        "[CGP-E040] the wiring key `CanGreet` is a consumer trait, but a key names a component",
    );
    assert_eq!(
        consumer_trait_as_key_help(&name),
        "name its component instead: `GreeterComponent`",
    );
}

#[test]
fn a_component_not_in_scope_names_its_import() {
    let name = ComponentNotImported {
        component: "ErrorTypeProviderComponent".to_owned(),
        path: "cgp::core::error::ErrorTypeProviderComponent".to_owned(),
    };
    assert_eq!(
        plan_component_not_imported(&name),
        "[CGP-E041] the component `ErrorTypeProviderComponent` is not in scope",
    );
    assert_eq!(
        component_not_imported_help(&name),
        "import it with `use cgp::core::error::ErrorTypeProviderComponent;`",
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
        plan_key_names_no_component(&name),
        "[CGP-E042] the wiring key `HasScalarTypeComponent` names no component",
    );
    assert_eq!(
        key_names_no_component_help(&name),
        "name the component of `HasScalarType` instead: `ScalarTypeProviderComponent`",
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
        plan_provider_not_declared(&without),
        "[CGP-E043] the provider `GreetHi` wired for `GreeterComponent` is not declared",
    );
    assert_eq!(provider_not_declared_help(&without), None);
    let with = ProviderNotDeclared {
        provider: "GreetHelo".to_owned(),
        key: "GreeterComponent".to_owned(),
        near_miss: Some("GreetHello".to_owned()),
    };
    assert_eq!(
        provider_not_declared_help(&with).as_deref(),
        Some("a provider of `GreeterComponent` with a similar name exists: `GreetHello`"),
    );
}

#[test]
fn a_cgp_impl_provider_not_declared_names_the_new_keyword() {
    let name = CgpImplProviderNotDeclared {
        provider: "GreetHello".to_owned(),
    };
    assert_eq!(
        plan_cgp_impl_provider_not_declared(&name),
        "[CGP-E038] the provider `GreetHello` is not declared",
    );
    assert_eq!(
        cgp_impl_provider_not_declared_help(&name),
        "declare it with `#[cgp_impl(new GreetHello)]`",
    );
}

#[test]
fn an_undeclared_path_type_has_a_help_only_for_a_whole_segment() {
    let segment = PathTypeNotDeclared {
        name: "Missing".to_owned(),
        whole_segment: true,
    };
    assert_eq!(
        plan_path_type_not_declared(&segment),
        "[CGP-E044] the type `Missing` in a wiring path is not declared",
    );
    assert_eq!(
        path_type_not_declared_help(&segment).as_deref(),
        Some(
            "declare or import the type `Missing`, or write the segment in lowercase to make it a \
             symbol"
        ),
    );
    let nested = PathTypeNotDeclared {
        name: "Missing".to_owned(),
        whole_segment: false,
    };
    assert_eq!(
        plan_path_type_not_declared(&nested),
        "[CGP-E044] the type `Missing` in a wiring path is not declared",
    );
    assert_eq!(path_type_not_declared_help(&nested), None);
}

#[test]
fn a_header_through_a_module_without_the_component_names_the_defining_module() {
    let name = ComponentNotInModule {
        component: "GreeterComponent".to_owned(),
        module: "crate::facade".to_owned(),
        trait_path: "crate::components::Greeter".to_owned(),
    };
    assert_eq!(
        plan_component_not_in_module(&name),
        "[CGP-E041] the component `GreeterComponent` is not in module `crate::facade`",
    );
    assert_eq!(
        component_not_in_module_note(&name),
        "the header names its provider trait through `crate::facade`, so the macro names the \
         trait's component through that module too",
    );
    assert_eq!(
        component_not_in_module_help(&name),
        "name the trait as `crate::components::Greeter`, through the module that defines its \
         component, or re-export `GreeterComponent` from `crate::facade` beside the trait",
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
        plan_component_private(&name),
        "[CGP-E041] the component `GreeterComponent` is private in `shop`",
    );
    assert_eq!(
        component_private_help(&name),
        "export `GreeterComponent` from `shop` beside the trait `Greeter`",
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
        plan_derived_component_name(&name),
        "[CGP-E070] the header derives the component `GComponent` from the trait name `G`, but \
         the component of `Greeter` is `GreeterComponent`",
    );
    assert_eq!(
        derived_component_name_note(&name).as_deref(),
        Some(
            "`G` imports `Greeter` under another name, so the import of `GreeterComponent` reads \
             as unused while the header names `G`"
        ),
    );
    assert_eq!(
        derived_component_name_help(&name).as_deref(),
        Some(
            "name the component in the attribute: `#[cgp_impl(new GreetHello: GreeterComponent)]`"
        ),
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
    assert_eq!(derived_component_name_note(&name), None);
    assert_eq!(
        derived_component_name_help(&name).as_deref(),
        Some("name the component in the attribute: `#[cgp_impl(new UnitArea: AreaComponent)]`"),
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
    assert_eq!(derived_component_name_note(&name), None);
}

// Property: the fix of a derived name says that it imports the component exactly when it does.
#[test]
fn a_derived_name_s_fix_says_whether_it_imports_the_component() {
    assert_eq!(
        derived_component_name_fix_message(false),
        "name the component in the attribute",
    );
    assert_eq!(
        derived_component_name_fix_message(true),
        "import the component and name it in the attribute",
    );
}
