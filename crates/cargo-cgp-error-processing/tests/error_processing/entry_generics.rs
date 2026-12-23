//! Tests for the wording of the mistakes in an entry's generic parameters.
//!
//! Each mistake's header and help are pure functions over its rustc-free model, so they are driven
//! over hand-built mistakes; the driver fills the same models in from the generated items an error
//! lands on.

use cargo_cgp_error_processing::{
    EntryParametersNotInKey, EntryTable, GenericDefaultImpl, LoopKeyWithoutVariable, ParameterUse,
    entry_parameters_not_in_key_help, generic_default_impl_help, loop_key_without_variable_help,
    plan_entry_parameters_not_in_key, plan_generic_default_impl, plan_loop_key_without_variable,
};

#[test]
fn a_loop_key_without_its_variable_names_both() {
    let mistake = LoopKeyWithoutVariable {
        context: "App".to_owned(),
        variable: "T".to_owned(),
        key: "@test.ShowImplComponent.String".to_owned(),
    };
    assert_eq!(
        plan_loop_key_without_variable(&mistake),
        "[CGP-E017] the `for` loop in the wiring of `App` binds `T`, but its key `@test.ShowImplComponent.String` does not use it",
    );
    assert_eq!(
        loop_key_without_variable_help(&mistake),
        "write `T` in the key where the type the loop covers goes",
    );
}

#[test]
fn a_default_impl_on_a_generic_impl_names_the_parameter() {
    let mistake = GenericDefaultImpl {
        provider: "ShowWithDisplay".to_owned(),
        key: "String".to_owned(),
        parameter: "T".to_owned(),
        provider_at_key: None,
    };
    assert_eq!(
        plan_generic_default_impl(&mistake),
        "[CGP-E018] `#[default_impl]` cannot register `ShowWithDisplay` for `String`, because the provider's impl is generic over `T`",
    );
    assert_eq!(
        generic_default_impl_help(&mistake),
        "write `ShowWithDisplay`'s impl for `String` alone, in the concise `#[cgp_impl]` form without `T`",
    );
}

#[test]
fn a_default_impl_on_a_generic_provider_struct_names_the_provider_at_the_key() {
    let mistake = GenericDefaultImpl {
        provider: "ShowWith<T>".to_owned(),
        key: "String".to_owned(),
        parameter: "T".to_owned(),
        provider_at_key: Some("ShowWith<String>".to_owned()),
    };
    assert_eq!(
        plan_generic_default_impl(&mistake),
        "[CGP-E018] `#[default_impl]` cannot register `ShowWith<T>` for `String`, because the provider's impl is generic over `T`",
    );
    assert_eq!(
        generic_default_impl_help(&mistake),
        "write the impl for `String` alone, as `#[cgp_impl(ShowWith<String>)]` with `String` in place of `T`",
    );
}

#[test]
fn an_entry_parameter_outside_the_key_names_the_entry_and_its_provider() {
    let mistake = EntryParametersNotInKey {
        table: EntryTable::Context("Person".to_owned()),
        key: "GreeterComponent".to_owned(),
        parameters: vec!["T".to_owned()],
        used: ParameterUse::Provider("GreetWith<T>".to_owned()),
    };
    assert_eq!(
        plan_entry_parameters_not_in_key(&mistake),
        "[CGP-E019] the entry for `GreeterComponent` in the wiring of `Person` binds `T`, but its key does not use it",
    );
    assert_eq!(
        entry_parameters_not_in_key_help(&mistake),
        "write a concrete type in place of `T` in `GreetWith<T>`, and remove `T` from the entry's generic parameters",
    );
}

#[test]
fn several_entry_parameters_are_named_together() {
    let mistake = EntryParametersNotInKey {
        table: EntryTable::Context("Person".to_owned()),
        key: "GreeterComponent".to_owned(),
        parameters: vec!["T".to_owned(), "U".to_owned()],
        used: ParameterUse::Provider("GreetPair<T, U>".to_owned()),
    };
    assert_eq!(
        plan_entry_parameters_not_in_key(&mistake),
        "[CGP-E019] the entry for `GreeterComponent` in the wiring of `Person` binds `T` and `U`, but its key does not use them",
    );
    assert_eq!(
        entry_parameters_not_in_key_help(&mistake),
        "write concrete types in place of `T` and `U` in `GreetPair<T, U>`, and remove `T` and `U` from the entry's generic parameters",
    );
}

// Property: the help for parameters that an entry uses outside a provider points at their uses, and
//   agrees in number with the parameters.
#[test]
fn an_entry_parameter_used_outside_a_provider_points_at_its_uses() {
    let mistake = |parameters: &[&str]| EntryParametersNotInKey {
        table: EntryTable::Context("Kiosk".to_owned()),
        key: "GreeterComponent".to_owned(),
        parameters: parameters.iter().map(|&p| p.to_owned()).collect(),
        used: ParameterUse::Value,
    };
    assert_eq!(
        entry_parameters_not_in_key_help(&mistake(&["T"])),
        "write a concrete type in place of `T` where the entry uses it, and remove `T` from the entry's generic parameters",
    );
    assert_eq!(
        entry_parameters_not_in_key_help(&mistake(&["T", "U"])),
        "write concrete types in place of `T` and `U` where the entry uses them, and remove `T` and `U` from the entry's generic parameters",
    );
}

#[test]
fn an_unused_entry_parameter_is_only_removed() {
    let mistake = EntryParametersNotInKey {
        table: EntryTable::Context("Robot".to_owned()),
        key: "GreeterComponent".to_owned(),
        parameters: vec!["T".to_owned()],
        used: ParameterUse::Unused,
    };
    assert_eq!(
        entry_parameters_not_in_key_help(&mistake),
        "remove `T` from the entry's generic parameters",
    );
}

#[test]
fn a_namespace_entry_names_the_namespace() {
    let mistake = EntryParametersNotInKey {
        table: EntryTable::Namespace("AppNamespace".to_owned()),
        key: "@app.GreeterComponent".to_owned(),
        parameters: vec!["T".to_owned()],
        used: ParameterUse::Provider("GreetWith<T>".to_owned()),
    };
    assert_eq!(
        plan_entry_parameters_not_in_key(&mistake),
        "[CGP-E019] the entry for `@app.GreeterComponent` in the namespace `AppNamespace` binds `T`, but its key does not use it",
    );
}
