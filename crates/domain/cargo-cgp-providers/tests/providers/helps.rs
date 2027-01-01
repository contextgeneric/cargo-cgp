//! The `help`s of the causes in what a component is wired to.

use cargo_cgp_providers::{
    Adapter, CoreProviderHint, EntryStatement, NotAProvider, NotAProviderFix, ProvidedComponent,
    WiringWithoutProviderFor,
};
use cargo_cgp_wiring::TypeStatement;

use super::support::{Leaf, app_cause, dependency_tree_leaf, fix_help_messages};

fn not_a_provider(adapters: Vec<(&str, Option<&str>)>) -> Leaf {
    Leaf::NotAProvider(NotAProvider {
        provider: "Double".to_owned(),
        provider_trait: "TryComputer".to_owned(),
        fix: NotAProviderFix {
            adapters: adapters
                .into_iter()
                .map(|(ty, import)| Adapter {
                    ty: ty.to_owned(),
                    import: import.map(str::to_owned),
                })
                .collect(),
            ..NotAProviderFix::default()
        },
    })
}

// Property: a non-provider gets a `help` naming the adapter the solver confirms, with its `use`
//   when the prelude lacks it (the error-code catalog's `CGP-E115`).
#[test]
fn a_non_provider_names_the_adapter_that_makes_it_one_with_its_import() {
    let leaf = not_a_provider(vec![(
        "Promote<Double>",
        Some("cgp::extra::handler::Promote"),
    )]);
    assert_eq!(
        fix_help_messages(&[app_cause(leaf)]),
        vec!["wire `Promote<Double>` in place of `Double`, with `use cgp::extra::handler::Promote;` in scope"
            .to_owned()]
    );
}

// Property: where a `type` statement serves, the help writes it in place of the adapter, with the
//   import of its short name where the wiring lacks it (the error-code catalog's `CGP-E115`).
#[test]
fn a_type_wired_as_a_provider_has_its_statement() {
    let wired = |import: Option<&str>| {
        Leaf::NotAProvider(NotAProvider {
            provider: "f64".to_owned(),
            provider_trait: "ScalarTypeProvider".to_owned(),
            fix: NotAProviderFix {
                adapters: vec![Adapter {
                    ty: "UseType<f64>".to_owned(),
                    import: None,
                }],
                statement: Some(EntryStatement {
                    statement: TypeStatement {
                        key: "Scalar".to_owned(),
                        import: import.map(str::to_owned),
                    },
                    ty: "f64".to_owned(),
                }),
                ..NotAProviderFix::default()
            },
        })
    };
    assert_eq!(
        fix_help_messages(&[app_cause(wired(None))]),
        ["write `type Scalar = f64;` in place of the entry, before all others"]
    );
    assert_eq!(
        fix_help_messages(&[app_cause(wired(Some(
            "crate::scalar_type_provider::Scalar"
        )))]),
        [
            "import `crate::scalar_type_provider::Scalar`, and write `type Scalar = f64;` in place of \
             the entry, before all others"
        ]
    );
}

// Property: several confirmed adapters are named as alternatives, and one in the prelude needs no
//   `use` (the error-code catalog's `CGP-E115`).
#[test]
fn several_adapters_are_named_alternatives_and_a_prelude_adapter_needs_no_import() {
    let leaf = not_a_provider(vec![
        ("WithProvider<Double>", None),
        ("Promote<Double>", None),
    ]);
    assert_eq!(
        fix_help_messages(&[app_cause(leaf)]),
        vec!["wire `WithProvider<Double>` or `Promote<Double>` in place of `Double`".to_owned()]
    );
    // Each adapter that the prelude lacks has its own `use`.
    let imported = not_a_provider(vec![
        ("Promote<Double>", Some("cgp::extra::handler::Promote")),
        (
            "TryPromote<Double>",
            Some("cgp::extra::handler::TryPromote"),
        ),
    ]);
    assert_eq!(
        fix_help_messages(&[app_cause(imported)]),
        vec![
            "wire `Promote<Double>` or `TryPromote<Double>` in place of `Double`, with `use \
             cgp::extra::handler::Promote;` and `use cgp::extra::handler::TryPromote;` in scope"
                .to_owned()
        ]
    );
}

// Property: a non-provider that provides another component for the same context gets a `help`
//   naming that component's key (the error-code catalog's `CGP-E115`).
#[test]
fn a_non_provider_that_provides_another_component_names_its_key() {
    let leaf = Leaf::NotAProvider(NotAProvider {
        provider: "SayBye".to_owned(),
        provider_trait: "Greeter".to_owned(),
        fix: NotAProviderFix {
            provides: vec![ProvidedComponent {
                provider_trait: "Farewell".to_owned(),
                component: "FarewellComponent".to_owned(),
            }],
            ..NotAProviderFix::default()
        },
    });
    assert_eq!(
        fix_help_messages(&[app_cause(leaf)]),
        vec![
            "`SayBye` provides `Farewell`: wire it under `FarewellComponent`, or wire a provider of `Greeter` here"
                .to_owned()
        ]
    );
    // Several components are named with a key for each.
    let provided = |provider_trait: &str| ProvidedComponent {
        provider_trait: provider_trait.to_owned(),
        component: format!("{provider_trait}Component"),
    };
    let several = Leaf::NotAProvider(NotAProvider {
        provider: "SayBye".to_owned(),
        provider_trait: "Greeter".to_owned(),
        fix: NotAProviderFix {
            provides: vec![provided("Farewell"), provided("Closer")],
            ..NotAProviderFix::default()
        },
    });
    assert_eq!(
        fix_help_messages(&[app_cause(several)]),
        vec![
            "`SayBye` provides `Farewell` and `Closer`: wire it under `FarewellComponent` or \
             `CloserComponent`, or wire a provider of `Greeter` here"
                .to_owned()
        ]
    );
}

fn core_hint(hint: CoreProviderHint) -> Leaf {
    Leaf::NotAProvider(NotAProvider {
        provider: "Wired".to_owned(),
        provider_trait: "Slot".to_owned(),
        fix: NotAProviderFix {
            core: Some(hint),
            ..NotAProviderFix::default()
        },
    })
}

// Property: a misused core provider gets the `help` naming what serves the slot: `UseFields` for a
//   multi-method getter, the `open` dispatch for `UseDelegate`, and the attribute that implements
//   the provider trait for `UseDispatch` or `UseDyn` (the error-code catalog's `CGP-E115`).
#[test]
fn a_misused_core_provider_names_what_serves_the_slot() {
    assert_eq!(
        fix_help_messages(&[app_cause(core_hint(CoreProviderHint::UseFields))]),
        vec!["wire `UseFields` in place of `Wired`, which reads each method's field by the method's name"
            .to_owned()]
    );
    let open = CoreProviderHint::OpenDispatch {
        component: "AreaCalculatorComponent".to_owned(),
        params: vec!["Shape".to_owned()],
    };
    assert_eq!(
        fix_help_messages(&[app_cause(core_hint(open))]),
        vec!["dispatch with `open AreaCalculatorComponent;` and one `@AreaCalculatorComponent.Shape: <provider>` entry per type, in place of `Wired`"
            .to_owned()]
    );
    // Each parameter of the component is a segment of the entry's path.
    let open_two = CoreProviderHint::OpenDispatch {
        component: "ComputerComponent".to_owned(),
        params: vec!["Code".to_owned(), "Input".to_owned()],
    };
    assert_eq!(
        fix_help_messages(&[app_cause(core_hint(open_two))]),
        vec!["dispatch with `open ComputerComponent;` and one `@ComputerComponent.Code.Input: <provider>` entry per type, in place of `Wired`"
            .to_owned()]
    );
    let dispatch = CoreProviderHint::DeriveDispatch {
        consumer: "CanEncode".to_owned(),
    };
    assert_eq!(
        fix_help_messages(&[app_cause(core_hint(dispatch))]),
        vec!["add `#[derive_dispatch]` to `CanEncode`, and mark the value each method dispatches on with `#[dispatch]`"
            .to_owned()]
    );
    let dyn_hint = CoreProviderHint::DeriveDyn {
        consumer: "CanGreet".to_owned(),
    };
    assert_eq!(
        fix_help_messages(&[app_cause(core_hint(dyn_hint))]),
        vec!["add `#[derive_dyn]` to `CanGreet`".to_owned()]
    );
}

// Property: a non-provider with nothing confirmed gets no `help` (the error-code catalog's
//   `CGP-E115`).
#[test]
fn a_non_provider_with_no_confirmed_adapter_gets_no_help() {
    assert!(fix_help_messages(&[app_cause(not_a_provider(Vec::new()))]).is_empty());
}

// Property: a hand-written wiring without `IsProviderFor` gets the `delegate_components!` entry to
//   write when its delegate is known, and no `help` otherwise (the error-code catalog's
//   `CGP-E128`).
#[test]
fn a_hand_written_wiring_names_the_entry_to_write_when_its_delegate_is_known() {
    let leaf = |delegate: Option<&str>| {
        Leaf::WiringWithoutProviderFor(WiringWithoutProviderFor {
            component: "GreeterComponent".to_owned(),
            owner: "App".to_owned(),
            delegate: delegate.map(str::to_owned),
        })
    };
    assert_eq!(
        dependency_tree_leaf(&leaf(Some("GreetHello"))),
        "[CGP-E128] the wiring of `GreeterComponent` on `App` has no `IsProviderFor` impl"
    );
    assert_eq!(
        fix_help_messages(&[app_cause(leaf(Some("GreetHello")))]),
        vec![
            "replace the hand-written `DelegateComponent` impl with `delegate_components! { App { GreeterComponent: GreetHello } }`"
                .to_owned()
        ]
    );
    // A `DelegateComponent` impl a macro wrote, or one from another crate, names no delegate, so
    // the cause carries no help.
    assert!(fix_help_messages(&[app_cause(leaf(None))]).is_empty());
}
