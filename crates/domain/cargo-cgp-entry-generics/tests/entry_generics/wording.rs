//! Tests for the wording of the mistakes in an entry's generic parameters.
//!
//! Each mistake's header and help are pure functions over its rustc-free model, so they are driven
//! over hand-built mistakes; the decisions fill the same models in from the generated items an
//! error lands on.

use cargo_cgp_entry_generics::{
    EntryParameter, EntryParametersNotInKey, EntryTable, GenericDefaultImpl,
    HelpEntryParametersNotInKey, HelpGenericDefaultImpl, HelpLoopKeyWithoutVariable,
    LoopKeyWithoutVariable, ParamKind, ParameterUse, PlanEntryParametersNotInKey,
    PlanGenericDefaultImpl, PlanLoopKeyWithoutVariable, ProviderUse,
};
use cargo_cgp_plan::{ClassHelper as _, ClassPlanner as _};

/// The parameter `name` of an entry.
fn parameter(name: &str, kind: ParamKind) -> EntryParameter {
    EntryParameter {
        name: name.to_owned(),
        kind,
    }
}

#[test]
fn a_loop_key_without_its_variable_names_both() {
    let mut mistake = LoopKeyWithoutVariable {
        table: EntryTable::Context("App".to_owned()),
        variable: "T".to_owned(),
        key: "@test.ShowImplComponent.String".to_owned(),
    };
    assert_eq!(
        PlanLoopKeyWithoutVariable::plan_class(&(), &mistake).header,
        "[CGP-E017] the `for` loop in the wiring of `App` binds `T`, but its key `@test.ShowImplComponent.String` does not use it",
    );
    mistake.table = EntryTable::Namespace("AppNamespace".to_owned());
    assert_eq!(
        PlanLoopKeyWithoutVariable::plan_class(&(), &mistake).header,
        "[CGP-E017] the `for` loop in the namespace `AppNamespace` binds `T`, but its key `@test.ShowImplComponent.String` does not use it",
    );
    assert_eq!(
        HelpLoopKeyWithoutVariable::class_helps(&(), &mistake),
        ["write `T` in the key where the type the loop covers goes"],
    );
}

#[test]
fn a_default_impl_on_a_generic_impl_names_the_parameter() {
    let mistake = GenericDefaultImpl {
        provider: "ShowWithDisplay".to_owned(),
        key: "String".to_owned(),
        parameter: "T".to_owned(),
        provider_use: ProviderUse::Unnamed,
    };
    assert_eq!(
        PlanGenericDefaultImpl::plan_class(&(), &mistake).header,
        "[CGP-E018] `#[default_impl]` cannot register `ShowWithDisplay` for `String`, because the provider's impl is generic over `T`",
    );
    assert_eq!(
        HelpGenericDefaultImpl::class_helps(&(), &mistake),
        [
            "write `ShowWithDisplay`'s impl for `String` alone, in the concise `#[cgp_impl]` form without `T`"
        ],
    );
}

#[test]
fn a_default_impl_on_a_generic_provider_struct_names_the_provider_at_the_key() {
    let mistake = GenericDefaultImpl {
        provider: "ShowWith<T>".to_owned(),
        key: "String".to_owned(),
        parameter: "T".to_owned(),
        provider_use: ProviderUse::AtKey("ShowWith<String>".to_owned()),
    };
    assert_eq!(
        PlanGenericDefaultImpl::plan_class(&(), &mistake).header,
        "[CGP-E018] `#[default_impl]` cannot register `ShowWith<T>` for `String`, because the provider's impl is generic over `T`",
    );
    assert_eq!(
        HelpGenericDefaultImpl::class_helps(&(), &mistake),
        [
            "write the impl for `String` alone, as `#[cgp_impl(ShowWith<String>)]` with `String` in place of `T`"
        ],
    );
}

// Property: for a parameter that the provider struct names and no key can stand for, the help asks
//   for one constant or one lifetime.
#[test]
fn a_default_impl_over_a_constant_or_a_lifetime_asks_for_one() {
    for (provider, parameter, provider_use, expected) in [
        (
            "ShowPadded<N>",
            "N",
            ProviderUse::Value,
            "write one value in place of `N` in `#[cgp_impl(ShowPadded<N>)]`, and remove `N` from \
             the impl's generic parameters",
        ),
        (
            "ShowRef<'a>",
            "'a",
            ProviderUse::Lifetime,
            "write one lifetime such as `'static` in place of `'a` in `#[cgp_impl(ShowRef<'a>)]`, \
             and remove `'a` from the impl's generic parameters",
        ),
    ] {
        let mistake = GenericDefaultImpl {
            provider: provider.to_owned(),
            key: "String".to_owned(),
            parameter: parameter.to_owned(),
            provider_use,
        };
        assert_eq!(
            HelpGenericDefaultImpl::class_helps(&(), &mistake),
            [expected]
        );
    }
}

#[test]
fn an_entry_parameter_outside_the_key_names_the_entry_and_its_provider() {
    let mistake = EntryParametersNotInKey {
        table: EntryTable::Context("Person".to_owned()),
        key: "GreeterComponent".to_owned(),
        parameters: vec![parameter("T", ParamKind::Type)],
        used: ParameterUse::Provider("GreetWith<T>".to_owned()),
    };
    assert_eq!(
        PlanEntryParametersNotInKey::plan_class(&(), &mistake).header,
        "[CGP-E019] the entry for `GreeterComponent` in the wiring of `Person` binds `T`, but its key does not use it",
    );
    assert_eq!(
        HelpEntryParametersNotInKey::class_helps(&(), &mistake),
        [
            "write a concrete type in place of `T` in `GreetWith<T>`, and remove `T` from the entry's generic parameters"
        ],
    );
}

#[test]
fn several_entry_parameters_are_named_together() {
    let mistake = EntryParametersNotInKey {
        table: EntryTable::Context("Person".to_owned()),
        key: "GreeterComponent".to_owned(),
        parameters: vec![
            parameter("T", ParamKind::Type),
            parameter("U", ParamKind::Type),
        ],
        used: ParameterUse::Provider("GreetPair<T, U>".to_owned()),
    };
    assert_eq!(
        PlanEntryParametersNotInKey::plan_class(&(), &mistake).header,
        "[CGP-E019] the entry for `GreeterComponent` in the wiring of `Person` binds `T` and `U`, but its key does not use them",
    );
    assert_eq!(
        HelpEntryParametersNotInKey::class_helps(&(), &mistake),
        [
            "write concrete types in place of `T` and `U` in `GreetPair<T, U>`, and remove `T` and `U` from the entry's generic parameters"
        ],
    );
}

// Property: the help for parameters that an entry uses outside a provider points at their uses, and
//   agrees in number with the parameters.
#[test]
fn an_entry_parameter_used_outside_a_provider_points_at_its_uses() {
    let mistake = |parameters: &[&str]| EntryParametersNotInKey {
        table: EntryTable::Context("Kiosk".to_owned()),
        key: "GreeterComponent".to_owned(),
        parameters: parameters
            .iter()
            .map(|&name| parameter(name, ParamKind::Type))
            .collect(),
        used: ParameterUse::Value,
    };
    assert_eq!(
        HelpEntryParametersNotInKey::class_helps(&(), &mistake(&["T"])),
        [
            "write a concrete type in place of `T` where the entry uses it, and remove `T` from the entry's generic parameters"
        ],
    );
    assert_eq!(
        HelpEntryParametersNotInKey::class_helps(&(), &mistake(&["T", "U"])),
        [
            "write concrete types in place of `T` and `U` where the entry uses them, and remove `T` and `U` from the entry's generic parameters"
        ],
    );
}

#[test]
fn an_unused_entry_parameter_is_only_removed() {
    let mistake = EntryParametersNotInKey {
        table: EntryTable::Context("Robot".to_owned()),
        key: "GreeterComponent".to_owned(),
        parameters: vec![parameter("T", ParamKind::Type)],
        used: ParameterUse::Unused,
    };
    assert_eq!(
        HelpEntryParametersNotInKey::class_helps(&(), &mistake),
        ["remove `T` from the entry's generic parameters"],
    );
}

#[test]
fn a_namespace_entry_names_the_namespace() {
    let mistake = EntryParametersNotInKey {
        table: EntryTable::Namespace("AppNamespace".to_owned()),
        key: "@app.GreeterComponent".to_owned(),
        parameters: vec![parameter("T", ParamKind::Type)],
        used: ParameterUse::Provider("GreetWith<T>".to_owned()),
    };
    assert_eq!(
        PlanEntryParametersNotInKey::plan_class(&(), &mistake).header,
        "[CGP-E019] the entry for `@app.GreeterComponent` in the namespace `AppNamespace` binds `T`, but its key does not use it",
    );
}

// Property: the help asks for what can stand in place of each parameter: a type, a value, or a
//   lifetime. It names the parameters of one kind together, and each kind once.
#[test]
fn the_help_asks_for_what_each_kind_of_parameter_takes() {
    let (ty, value, lifetime) = (ParamKind::Type, ParamKind::Const, ParamKind::Lifetime);
    let help = |parameters: &[(&str, ParamKind)]| {
        HelpEntryParametersNotInKey::class_helps(
            &(),
            &EntryParametersNotInKey {
                table: EntryTable::Context("Person".to_owned()),
                key: "GreeterComponent".to_owned(),
                parameters: parameters
                    .iter()
                    .map(|&(name, kind)| parameter(name, kind))
                    .collect(),
                used: ParameterUse::Provider("Greet".to_owned()),
            },
        )
    };
    for (parameters, expected) in [
        (
            &[("N", value)][..],
            "write a value in place of `N` in `Greet`, and remove `N` from",
        ),
        (
            &[("N", value), ("M", value)],
            "write values in place of `N` and `M` in `Greet`, and remove `N` and `M` from",
        ),
        (
            &[("'a", lifetime)],
            "write a lifetime such as `'static` in place of `'a` in `Greet`, and remove `'a` from",
        ),
        (
            &[("'a", lifetime), ("'b", lifetime)],
            "write lifetimes such as `'static` in place of `'a` and `'b` in `Greet`, and remove \
             `'a` and `'b` from",
        ),
        (
            &[("T", ty), ("N", value), ("U", ty)],
            "write concrete types in place of `T` and `U` and a value in place of `N` in `Greet`, \
             and remove `T`, `N`, and `U` from",
        ),
        (
            &[("'a", lifetime), ("T", ty), ("N", value)],
            "write a lifetime such as `'static` in place of `'a`, a concrete type in place of `T`, \
             and a value in place of `N` in `Greet`, and remove `'a`, `T`, and `N` from",
        ),
    ] {
        let expected = format!("{expected} the entry's generic parameters");
        assert_eq!(help(parameters), [expected]);
    }
}
