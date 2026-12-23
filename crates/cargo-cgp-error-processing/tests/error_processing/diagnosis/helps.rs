//! The `help` lines a plan attaches: the fix each kind of cause calls for, merged per owner.

use cargo_cgp_error_processing::{
    Adapter, AdapterFix, BorrowShape, Causes, CopiedFieldFix, CoreProviderFix, CoreProviderHint,
    DeriveFix, DispatchMismatchFix, DispatchMismatchOwner, EntryFix, ErrorKindFix, ErrorRoute,
    FieldFix, FormatTrait, KeySegment, KeySegmentFix, MethodFix, NearMiss, PartialKind, PayloadFix,
    ProvidedComponent, ProvidesFix, RoutingFix, RoutingHint, SuggestedCall, borrowed_type,
};

use super::*;

/// A missing field `name` on `owner`, confirmed to be fixed by adding it, whose requirement states
/// `ty` as its type.
fn typed_missing_field(name: &str, owner: &str, ty: Option<&str>) -> Leaf {
    Leaf::Field(Field {
        name: name.to_owned(),
        owner: owner.to_owned(),
        issue: FieldIssue::Missing,
        fix: FieldFix {
            confirmed: true,
            ty: ty.map(str::to_owned),
            similar: None,
            index_tag: None,
        },
    })
}

/// A cause with one path from `CanRun` on `App` down to `leaf`.
fn app_cause(leaf: Leaf) -> Cause {
    one_path(leaf, vec![consumer("CanRun", "App")])
}

// Property: a field without its derive gets the derive `help` and the `CGP-E111` lead (the
//   error-code catalog's `CGP-E111`).
#[test]
fn plans_a_missing_derive_with_a_help() {
    let leaf = field_leaf("height", "Rectangle", FieldIssue::Present);
    let resolved = cgp_resolved(
        "Rectangle",
        &["CanCalculateArea"],
        vec![one_path(
            leaf,
            vec![consumer("CanCalculateArea", "Rectangle")],
        )],
    );
    let plan = plan_resolved(
        DiagKind::Check,
        Some(
            "the trait bound `Rectangle: CanUseComponent<AreaCalculatorComponent>` is not satisfied",
        ),
        &resolved,
        &empty_names(),
    );

    assert_eq!(
        plan.helps,
        vec!["add `#[derive(HasField)]` to `Rectangle`".to_owned()]
    );
    assert!(notes(&plan)[0].starts_with(
        "root cause: [CGP-E111] `HasField` not derived for field `height` of `Rectangle`"
    ));
}

// Property: a field reached through a `Deref` target that lacks the derive gets the derive `help`
//   on the target (the error-code catalog's `CGP-E111`).
#[test]
fn a_deref_target_help_points_at_the_target() {
    let leaf = Leaf::Field(Field {
        name: "name".to_owned(),
        owner: "App".to_owned(),
        issue: FieldIssue::PresentViaDeref {
            target: "AppFields".to_owned(),
        },
        fix: FieldFix::default(),
    });
    let resolved = cgp_resolved(
        "App",
        &["CanGreet"],
        vec![one_path(leaf, vec![consumer("CanGreet", "App")])],
    );
    let plan = plan_resolved(DiagKind::Check, None, &resolved, &empty_names());
    assert_eq!(
        plan.helps,
        vec!["add `#[derive(HasField)]` to `AppFields`".to_owned()]
    );
}

// Property: a confirmed missing field's `help` names the type its requirement states
//   (`fix_help_messages`'s doc).
#[test]
fn a_missing_field_help_names_the_type_its_requirement_states() {
    let causes = [app_cause(typed_missing_field("height", "App", Some("f64")))];
    assert_eq!(
        fix_help_messages(&causes),
        vec!["add the field `height: f64` to `App`".to_owned()]
    );
}

// Property: missing fields on one struct share one `help`, naming them in written order
//   (`fix_help_messages`'s doc).
#[test]
fn missing_fields_on_one_struct_share_one_help_in_written_order() {
    let causes = [
        app_cause(typed_missing_field("alpha", "App", Some("u64"))),
        app_cause(typed_missing_field("beta", "App", None)),
        app_cause(typed_missing_field("gamma", "App", Some("String"))),
        app_cause(typed_missing_field("delta", "Other", Some("u8"))),
    ];
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "add the fields `alpha: u64`, `beta`, and `gamma: String` to `App`".to_owned(),
            "add the field `delta: u8` to `Other`".to_owned(),
        ]
    );
}

// Property: missing wiring on one context shares one `help`, naming each key (`fix_help_messages`'s
//   doc).
#[test]
fn missing_wiring_on_one_context_shares_one_help() {
    let wiring = |component: &str| {
        Leaf::MissingWiring(MissingWiring {
            component: component.to_owned(),
            owner: "App".to_owned(),
            similar: NearMiss::default(),
            routing: RoutingFix::default(),
        })
    };
    let causes = [
        app_cause(wiring("FooComponent")),
        app_cause(Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@app.BarComponent".to_owned(),
            context: "App".to_owned(),
            similar: NearMiss::default(),
            segment: KeySegmentFix::default(),
            nil_payload: cargo_cgp_error_processing::NilPayloadFix::default(),
        })),
    ];
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "wire `FooComponent` and `@app.BarComponent` to providers in the wiring of `App`"
                .to_owned()
        ]
    );
}

// Property: a missing component's routing hint gives the route the wiring lacks, before the help to
//   wire the component, and two components that lack one namespace join share one help (the
//   error-code catalog's `CGP-E113`).
#[test]
fn a_routing_hint_names_the_route_the_wiring_lacks() {
    let wiring = |component: &str, hint: RoutingHint| {
        Leaf::MissingWiring(MissingWiring {
            component: component.to_owned(),
            owner: "App".to_owned(),
            similar: NearMiss::default(),
            routing: RoutingFix(Some(hint)),
        })
    };
    let joined = [
        app_cause(wiring("LogFilterComponent", RoutingHint::JoinNamespace)),
        app_cause(wiring("LoggerComponent", RoutingHint::JoinNamespace)),
    ];
    assert_eq!(
        fix_help_messages(&joined),
        vec![
            "add `namespace DefaultNamespace;` to the wiring of `App`".to_owned(),
            "wire `LogFilterComponent` and `LoggerComponent` to providers in the wiring of `App`"
                .to_owned(),
        ]
    );
    let inherited = RoutingHint::InheritNamespace {
        namespace: "AppNamespace".to_owned(),
    };
    assert_eq!(
        fix_help_messages(&[app_cause(wiring("LogFilterComponent", inherited))])[0],
        "make `AppNamespace` inherit `DefaultNamespace`, as \
         `cgp_namespace! { new AppNamespace: DefaultNamespace { … } }`"
    );
    assert_eq!(
        fix_help_messages(&[app_cause(wiring("ErrorRaiserComponent", RoutingHint::Open))])[0],
        "add `open ErrorRaiserComponent;` to the wiring of `App`, before its entries"
    );
}

// Property: a near miss that lacks a parameter's segment gets the help naming the parameter and the
//   generic key in place of the near-miss help, before the wiring help (the error-code catalog's
//   `CGP-E113`).
#[test]
fn a_near_miss_without_a_segment_names_the_generic_key() {
    let leaf = Leaf::MissingRedirectWiring(MissingRedirectWiring {
        path: "@ComputerComponent.Area.Shape".to_owned(),
        context: "App".to_owned(),
        similar: NearMiss(Some("@ComputerComponent.Shape".to_owned())),
        segment: KeySegmentFix(Some(KeySegment {
            param: "Code".to_owned(),
            key: "@ComputerComponent.<Code> Code.Shape".to_owned(),
        })),
        nil_payload: cargo_cgp_error_processing::NilPayloadFix::default(),
    });
    assert_eq!(
        fix_help_messages(&[app_cause(leaf)]),
        vec![
            "the key `@ComputerComponent.Shape` lacks a segment for the parameter `Code` of \
             `ComputerComponent`; write it as `@ComputerComponent.<Code> Code.Shape`"
                .to_owned(),
            "wire `@ComputerComponent.Area.Shape` to a provider in the wiring of `App`".to_owned(),
        ]
    );
}

// Property: missing entries share one `help` per table (`fix_help_messages`'s doc).
#[test]
fn missing_entries_share_one_help_per_table() {
    let entry = |key: &str, table: &str| {
        Leaf::MissingDispatchEntry(MissingDispatchEntry {
            key: key.to_owned(),
            table: table.to_owned(),
        })
    };
    let causes = [
        app_cause(entry("u64", "Handlers")),
        app_cause(entry("String", "Handlers")),
        app_cause(entry("u64", "Bundle")),
    ];
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "add entries for `u64` and `String` to `Handlers`".to_owned(),
            "add an entry for `u64` to `Bundle`".to_owned(),
        ]
    );
}

// Property: mixed causes get one `help` per kind and owner, in the order the causes are listed, and
//   an ordinary bound, a non-provider without a confirmed fix, and a provider for other arguments
//   add none (`fix_help_messages`'s doc).
#[test]
fn mixed_causes_get_one_help_per_kind_in_cause_order() {
    let causes = [
        app_cause(Leaf::MissingWiring(MissingWiring {
            component: "FooComponent".to_owned(),
            owner: "App".to_owned(),
            similar: NearMiss::default(),
            routing: RoutingFix::default(),
        })),
        app_cause(typed_missing_field("name", "App", Some("String"))),
        app_cause(field_leaf("width", "Rectangle", FieldIssue::Present)),
        app_cause(Leaf::Bound(Bound {
            summary: "f64: Eq".to_owned(),
            fix: cargo_cgp_error_processing::BoundFix::default(),
        })),
        app_cause(Leaf::NotAProvider(NotAProvider {
            provider: "Request".to_owned(),
            adapter: AdapterFix::default(),
            provides: ProvidesFix::default(),
            core: CoreProviderFix::default(),
            provider_trait: "Handler".to_owned(),
        })),
        app_cause(Leaf::ProviderForOtherArguments(ProviderForOtherArguments {
            provider: "Double".to_owned(),
            provider_trait: "Computer".to_owned(),
            param: Some("Input".to_owned()),
            provided: vec!["u64".to_owned()],
            required: "String".to_owned(),
        })),
    ];
    // An ordinary bound, a non-provider, and a provider for other arguments carry no help of their
    // own.
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "wire `FooComponent` to a provider in the wiring of `App`".to_owned(),
            "add the field `name: String` to `App`".to_owned(),
            "add `#[derive(HasField)]` to `Rectangle`".to_owned(),
        ]
    );
}

// Property: a field is named with its type only when every route to it agrees on the type (the
//   error-code catalog's `CGP-E110`;
//   cgp-knowledge-base/cargo-cgp/implementation/causes/fields.md).
#[test]
fn a_field_reached_with_two_required_types_is_one_cause_named_without_a_type() {
    // The required type is not part of the cause's identity, so the two routes stay one cause; they
    // disagree on the type, so the help names the field alone.
    let causes = Causes::from_sub_chains([
        (
            typed_missing_field("height", "App", Some("f64")),
            vec![consumer("CanRun", "App")],
        ),
        (
            typed_missing_field("height", "App", Some("u32")),
            vec![consumer("CanWalk", "App")],
        ),
    ]);
    assert_eq!(causes.len(), 1);
    assert_eq!(
        fix_help_messages(&causes),
        vec!["add the field `height` to `App`".to_owned()]
    );

    // Routes that agree keep the type.
    let causes = Causes::from_sub_chains([
        (
            typed_missing_field("height", "App", Some("f64")),
            vec![consumer("CanRun", "App")],
        ),
        (
            typed_missing_field("height", "App", Some("f64")),
            vec![consumer("CanWalk", "App")],
        ),
    ]);
    assert_eq!(
        fix_help_messages(&causes),
        vec!["add the field `height: f64` to `App`".to_owned()]
    );
}

// Property: a missing field whose fix is not confirmed on every route gets no add-field `help`
//   (`fix_help_messages`'s doc).
#[test]
fn a_missing_field_whose_fix_is_unconfirmed_gets_no_help() {
    // Its struct implements `HasField` for no field, so the derive may be missing as well.
    let leaf = Leaf::Field(Field {
        name: "name".to_owned(),
        owner: "App".to_owned(),
        issue: FieldIssue::Missing,
        fix: FieldFix::default(),
    });
    assert!(fix_help_messages(&[app_cause(leaf.clone())]).is_empty());

    // One route that cannot confirm the fix makes the merged cause unconfirmed.
    let causes = Causes::from_sub_chains([
        (
            typed_missing_field("name", "App", Some("String")),
            vec![consumer("CanRun", "App")],
        ),
        (leaf, vec![consumer("CanWalk", "App")]),
    ]);
    assert!(fix_help_messages(&causes).is_empty());
}

// Property: a key holding a reference or an erased lifetime gets no `help`, since it cannot be
//   pasted, while a `Symbol!` character that spells `'_'` is no lifetime (the error-code catalog's
//   `CGP-E113`).
#[test]
fn a_key_holding_a_reference_gets_no_help() {
    // The lifetime is erased, so the key cannot be pasted as written.
    let causes = [
        app_cause(Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@ItemEncoderComponent.&u64".to_owned(),
            context: "App".to_owned(),
            similar: NearMiss::default(),
            segment: KeySegmentFix::default(),
            nil_payload: cargo_cgp_error_processing::NilPayloadFix::default(),
        })),
        app_cause(Leaf::MissingDispatchEntry(MissingDispatchEntry {
            key: "&str".to_owned(),
            table: "Handlers".to_owned(),
        })),
    ];
    assert!(fix_help_messages(&causes).is_empty());

    // An erased lifetime argument cannot be pasted either, while a `'_'` spelled out in a
    // `Symbol!` is a character of the key, which reads as written once resugared.
    let causes = [
        app_cause(Leaf::MissingDispatchEntry(MissingDispatchEntry {
            key: "Wrap<'_>".to_owned(),
            table: "Handlers".to_owned(),
        })),
        app_cause(Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "PathCons<Symbol<3, Chars<'a', Chars<'_', Chars<'b', Nil>>>>, Nil>".to_owned(),
            context: "App".to_owned(),
            similar: NearMiss::default(),
            segment: KeySegmentFix::default(),
            nil_payload: cargo_cgp_error_processing::NilPayloadFix::default(),
        })),
    ];
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "wire `PathCons<Symbol<3, Chars<'a', Chars<'_', Chars<'b', Nil>>>>, Nil>` to a \
             provider in the wiring of `App`"
                .to_owned()
        ]
    );
}

// Property: the postcondition of `fix_help_messages`, that a near miss comes before its cause's
//   fix. The wiring cause's fix merges into the help the path cause opened, so its near miss moves
//   ahead of that merged help rather than after it.
#[test]
fn a_near_miss_is_named_before_the_fix() {
    let field = Leaf::Field(Field {
        name: "frist_name".to_owned(),
        owner: "Person".to_owned(),
        issue: FieldIssue::Missing,
        fix: FieldFix {
            confirmed: true,
            ty: Some("String".to_owned()),
            similar: Some("first_name".to_owned()),
            index_tag: None,
        },
    });
    let path = Leaf::MissingRedirectWiring(MissingRedirectWiring {
        path: "@app.GreeterComponent".to_owned(),
        context: "App".to_owned(),
        similar: NearMiss(Some("@App.GreeterComponent".to_owned())),
        segment: KeySegmentFix::default(),
        nil_payload: cargo_cgp_error_processing::NilPayloadFix::default(),
    });
    let wiring = Leaf::MissingWiring(MissingWiring {
        component: "GreeterComponent".to_owned(),
        owner: "App".to_owned(),
        similar: NearMiss(Some("@app.GreeterComponent".to_owned())),
        routing: RoutingFix::default(),
    });
    let causes = [app_cause(field), app_cause(path), app_cause(wiring)];
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "a similar field exists on `Person`: `first_name`".to_owned(),
            "add the field `frist_name: String` to `Person`".to_owned(),
            "a similar key exists in the wiring of `App`: `@App.GreeterComponent`".to_owned(),
            "a similar key exists in the wiring of `App`: `@app.GreeterComponent`".to_owned(),
            "wire `@app.GreeterComponent` and `GreeterComponent` to providers in the wiring of \
             `App`"
                .to_owned(),
        ]
    );
}

// Property: a near miss is named even when its cause's own fix is not confirmed
//   (`fix_help_messages`'s doc).
#[test]
fn a_near_miss_needs_no_confirmed_fix() {
    // A struct that does not derive `HasField` gets no add-field help, but its similar field is
    // still named.
    let field = Leaf::Field(Field {
        name: "widht".to_owned(),
        owner: "Shape".to_owned(),
        issue: FieldIssue::Missing,
        fix: FieldFix {
            similar: Some("width".to_owned()),
            ..FieldFix::default()
        },
    });
    assert_eq!(
        fix_help_messages(&[app_cause(field)]),
        vec!["a similar field exists on `Shape`: `width`".to_owned()]
    );
}

fn not_a_provider(adapters: Vec<(&str, Option<&str>)>) -> Leaf {
    Leaf::NotAProvider(NotAProvider {
        provider: "Double".to_owned(),
        provider_trait: "TryComputer".to_owned(),
        provides: ProvidesFix::default(),
        core: CoreProviderFix::default(),
        adapter: AdapterFix(
            adapters
                .into_iter()
                .map(|(ty, import)| Adapter {
                    ty: ty.to_owned(),
                    import: import.map(str::to_owned),
                })
                .collect(),
        ),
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
        adapter: AdapterFix::default(),
        provides: ProvidesFix(vec![ProvidedComponent {
            provider_trait: "Farewell".to_owned(),
            component: "FarewellComponent".to_owned(),
        }]),
        core: CoreProviderFix::default(),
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
        adapter: AdapterFix::default(),
        provides: ProvidesFix(vec![provided("Farewell"), provided("Closer")]),
        core: CoreProviderFix::default(),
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
        adapter: AdapterFix::default(),
        provides: ProvidesFix::default(),
        core: CoreProviderFix(Some(hint)),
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

// Property: a tuple-struct field written as a string tag gets the `Index` tag `help` alone, since a
//   tuple struct cannot gain a named field (the error-code catalog's `CGP-E110`).
#[test]
fn a_tuple_field_tagged_by_a_string_names_its_index_tag() {
    // A tuple struct cannot gain a named field, so only the `Index` tag is named.
    let field = Leaf::Field(Field {
        name: "0".to_owned(),
        owner: "Pair".to_owned(),
        issue: FieldIssue::Missing,
        fix: FieldFix {
            index_tag: Some("Index<0>".to_owned()),
            ..FieldFix::default()
        },
    });
    assert_eq!(
        fix_help_messages(&[app_cause(field)]),
        vec![
            "a field of the tuple struct `Pair` is keyed by `Index<0>`, not by `Symbol!(\"0\")`"
                .to_owned()
        ]
    );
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
            delegate: EntryFix(delegate.map(str::to_owned)),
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

// Property: an unbounded type parameter gets the `help` naming the bound to add (the error-code
//   catalog's `CGP-E129`).
#[test]
fn an_unbounded_parameter_names_the_bound_to_add() {
    let leaf = Leaf::UnboundedParameter(UnboundedParameter {
        param: "Context".to_owned(),
        trait_name: "CanGreet".to_owned(),
        item: "run".to_owned(),
    });
    assert_eq!(
        dependency_tree_leaf(&leaf),
        "[CGP-E129] the type parameter `Context` of `run` is not bounded by `CanGreet`"
    );
    assert_eq!(
        fix_help_messages(&[app_cause(leaf)]),
        vec!["add the bound `Context: CanGreet` to `run`".to_owned()]
    );
}

/// A field `field` of `App`, of type `field_ty`, read by value through `CopyField`.
fn copied_field(field: &str, field_ty: &str, borrow: BorrowShape, clone: bool) -> Leaf {
    Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy {
        field: field.to_owned(),
        owner: "App".to_owned(),
        field_ty: field_ty.to_owned(),
        fix: CopiedFieldFix { borrow, clone },
    })
}

// Property: a field read by value whose type is not `Copy` gets the `CGP-E131` lead and one
//   `help`. The `help` borrows the field, and it offers `CloneField` with its `use` only for a type
//   that is `Clone` (the error-code catalog's `CGP-E131`).
#[test]
fn a_copied_field_names_the_borrow_and_the_clone_when_it_is_clone() {
    let clonable = copied_field("name", "String", BorrowShape::Str, true);
    assert_eq!(
        dependency_tree_leaf(&clonable),
        "[CGP-E131] the field `name` of `App` is read by value, and `String` is not `Copy`"
    );
    assert_eq!(
        fix_help_messages(&[app_cause(clonable)]),
        vec![
            "borrow the field, as `name: &str`, or clone it, as `#[implicit(CloneField)] name: \
             String` with `use cgp::core::field::impls::CloneField;`"
                .to_owned()
        ]
    );
    let unclonable = copied_field("handle", "Handle", BorrowShape::Ref, false);
    assert_eq!(
        fix_help_messages(&[app_cause(unclonable)]),
        vec!["borrow the field, as `handle: &Handle`".to_owned()]
    );
}

// Property: the postcondition of borrowed_type, one case per shape.
#[test]
fn a_borrow_takes_the_form_of_its_field_type() {
    assert_eq!(borrowed_type(BorrowShape::Str, "String"), "&str");
    assert_eq!(
        borrowed_type(BorrowShape::OptionStr, "Option<String>"),
        "Option<&str>"
    );
    assert_eq!(borrowed_type(BorrowShape::Ref, "Config"), "&Config");
}

// Property: one copied field reached by two routes keeps `CloneField` in its `help` only when
//   both routes confirm `Clone`. The reconciled fix must hold for every route.
#[test]
fn a_copied_field_keeps_the_clone_only_when_every_route_confirms_it() {
    let helps = helps_of_two_routes([
        copied_field("name", "String", BorrowShape::Str, true),
        copied_field("name", "String", BorrowShape::Str, false),
    ]);
    assert_eq!(helps, vec!["borrow the field, as `name: &str`".to_owned()]);
}

fn source_without_kind(
    source: &str,
    local: bool,
    format: Option<FormatTrait>,
    route: Option<ErrorRoute>,
) -> Leaf {
    Leaf::SourceWithoutErrorKind(SourceWithoutErrorKind {
        source: source.to_owned(),
        context: "App".to_owned(),
        fix: ErrorKindFix {
            local,
            format,
            route,
        },
    })
}

fn bare_key() -> Option<ErrorRoute> {
    Some(ErrorRoute::BareKey {
        component: "ErrorRaiserComponent".to_owned(),
        provider: "RaiseAnyhowError".to_owned(),
    })
}

fn open() -> Option<ErrorRoute> {
    Some(ErrorRoute::Redirect {
        path: "@ErrorRaiserComponent".to_owned(),
    })
}

// Property: a source error without an error kind gets the `CGP-E132` lead, the impl `help` only
//   for a type the program owns, and a route `help` in the form of the context's wiring only when
//   a formatting trait holds; the route `help` opens with "or" after the impl `help` (the
//   error-code catalog's `CGP-E132`).
#[test]
fn a_source_without_an_error_kind_names_the_impl_and_the_route_its_wiring_takes() {
    let local_bare = source_without_kind("ConfigError", true, Some(FormatTrait::Debug), bare_key());
    assert_eq!(
        dependency_tree_leaf(&local_bare),
        "[CGP-E132] `ConfigError` has no error kind: it does not implement `core::error::Error`"
    );
    assert_eq!(
        fix_help_messages(&[app_cause(local_bare)]),
        vec![
            "implement `core::error::Error` for `ConfigError`".to_owned(),
            "or replace `ErrorRaiserComponent: RaiseAnyhowError` with `open ErrorRaiserComponent;` \
             and one entry for each source type the context raises, with `ConfigError`'s routed \
             to a raiser that formats it through `Debug`"
                .to_owned(),
        ]
    );
    let foreign_open = source_without_kind("String", false, Some(FormatTrait::Display), open());
    assert_eq!(
        fix_help_messages(&[app_cause(foreign_open)]),
        vec![
            "route `String` to a raiser that formats it through `Display`, with its entry \
             `@ErrorRaiserComponent.String`"
                .to_owned()
        ]
    );
    let redirected = source_without_kind(
        "ConfigError",
        false,
        Some(FormatTrait::Debug),
        Some(ErrorRoute::Redirect {
            path: "@app.errors".to_owned(),
        }),
    );
    assert_eq!(
        fix_help_messages(&[app_cause(redirected)]),
        vec![
            "route `ConfigError` to a raiser that formats it through `Debug`, with its entry \
             `@app.errors.ConfigError`"
                .to_owned()
        ],
        "a key redirected to a path of the program's own names the entry under that path"
    );
    let unrouted = source_without_kind("ConfigError", true, Some(FormatTrait::Debug), None);
    assert_eq!(
        fix_help_messages(&[app_cause(unrouted)]),
        vec!["implement `core::error::Error` for `ConfigError`".to_owned()]
    );
    let unformatted = source_without_kind("Opaque", false, None, bare_key());
    assert!(fix_help_messages(&[app_cause(unformatted)]).is_empty());
}

// Concern: a source holding an erased lifetime would give an entry the reader cannot paste.
// Handled: the route `help` is left out for a source that is no typeable key.
#[test]
fn a_source_with_an_erased_lifetime_gets_no_route_help() {
    let borrowed = source_without_kind("&'_ str", false, Some(FormatTrait::Display), open());
    assert!(fix_help_messages(&[app_cause(borrowed)]).is_empty());
}

// Property: one source reached by two routes keeps a route `help` only when both routes read the
//   same wiring form, and the impl `help` only when both find the type local.
#[test]
fn a_source_without_an_error_kind_keeps_only_the_fixes_every_route_agrees_on() {
    let helps = helps_of_two_routes([
        source_without_kind("ConfigError", true, Some(FormatTrait::Debug), bare_key()),
        source_without_kind("ConfigError", true, Some(FormatTrait::Debug), open()),
    ]);
    assert_eq!(
        helps,
        vec!["implement `core::error::Error` for `ConfigError`".to_owned()]
    );
    let helps = helps_of_two_routes([
        source_without_kind("ConfigError", true, None, None),
        source_without_kind("ConfigError", false, None, None),
    ]);
    assert!(
        helps.is_empty(),
        "routes that disagree on the type's crate drop the impl help"
    );
}

/// The `help`s of one cause reached by two routes, one ending at each of `leaves`.
fn helps_of_two_routes(leaves: [Leaf; 2]) -> Vec<String> {
    let [first, second] = leaves;
    let causes = Causes::from_sub_chains([
        (first, vec![consumer("CanRun", "App")]),
        (second, vec![consumer("CanWalk", "App")]),
    ]);
    assert_eq!(causes.len(), 1, "the two routes are one cause");
    fix_help_messages(&causes)
}

// Property: for all causes reached by several routes, a fix one route names and another does not,
//   or names differently, is dropped, since it would not fix every route's requirement.
#[test]
fn routes_that_disagree_on_a_fix_drop_its_help() {
    let provides = |component: &str| {
        Leaf::NotAProvider(NotAProvider {
            provider: "SayBye".to_owned(),
            provider_trait: "Greeter".to_owned(),
            adapter: AdapterFix::default(),
            provides: ProvidesFix(vec![ProvidedComponent {
                provider_trait: "Farewell".to_owned(),
                component: component.to_owned(),
            }]),
            core: CoreProviderFix::default(),
        })
    };
    let derive = |derive: &str| {
        Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
            owner: "Shape".to_owned(),
            trait_name: "HasFields".to_owned(),
            derive: DeriveFix(Some(derive.to_owned())),
        })
    };
    let delegate = |provider: &str| {
        Leaf::WiringWithoutProviderFor(WiringWithoutProviderFor {
            component: "GreeterComponent".to_owned(),
            owner: "App".to_owned(),
            delegate: EntryFix(Some(provider.to_owned())),
        })
    };
    let call = |method: &str, replaces: Option<&str>| {
        MethodFix(Some(SuggestedCall {
            method: method.to_owned(),
            replaces: replaces.map(str::to_owned),
            trait_path: None,
        }))
    };
    let not_optional = |method: &str| {
        Leaf::FieldNotOptional(FieldNotOptional {
            name: "port".to_owned(),
            owner: "Config".to_owned(),
            convert: call(method, None),
        })
    };
    let partial = |method: &str| {
        Leaf::PartialLacksDataTrait(PartialLacksDataTrait {
            kind: PartialKind::Extractor,
            target: "Shape".to_owned(),
            trait_name: "HasExtractor".to_owned(),
            replacement: call(method, Some("downcast")),
        })
    };
    let open = CoreProviderHint::OpenDispatch {
        component: "AreaCalculatorComponent".to_owned(),
        params: vec!["Shape".to_owned()],
    };

    // Each pair differs only in the fix one route found, so a help naming either would not fix the
    // other route's requirement.
    let disagreeing = [
        [
            not_a_provider(vec![("Promote<Double>", None)]),
            not_a_provider(vec![("WithProvider<Double>", None)]),
        ],
        [provides("FarewellComponent"), provides("ByeComponent")],
        [core_hint(CoreProviderHint::UseFields), core_hint(open)],
        [derive("HasFields"), derive("CgpData")],
        [delegate("GreetHello"), delegate("GreetBye")],
        [not_optional("to_optional"), not_optional("into_optional")],
        [partial("downcast_fields"), partial("downcast_variants")],
    ];
    for leaves in disagreeing {
        let helps = helps_of_two_routes(leaves.clone());
        assert!(helps.is_empty(), "{leaves:?} kept {helps:?}");
    }

    // A near miss or a tuple field's tag one route names and the other does not, or names
    // differently, is dropped the same way.
    let field = |similar: Option<&str>, index_tag: Option<&str>| {
        Leaf::Field(Field {
            name: "frist".to_owned(),
            owner: "Person".to_owned(),
            issue: FieldIssue::Missing,
            fix: FieldFix {
                confirmed: false,
                ty: None,
                similar: similar.map(str::to_owned),
                index_tag: index_tag.map(str::to_owned),
            },
        })
    };
    let near = |name: Option<&str>| NearMiss(name.map(str::to_owned));
    let wiring = |similar: Option<&str>| {
        Leaf::MissingWiring(MissingWiring {
            component: "GreeterComponent".to_owned(),
            owner: "App".to_owned(),
            similar: near(similar),
            routing: RoutingFix::default(),
        })
    };
    let redirect = |similar: Option<&str>| {
        Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@app.Greeter&".to_owned(),
            context: "App".to_owned(),
            similar: near(similar),
            segment: KeySegmentFix::default(),
            nil_payload: cargo_cgp_error_processing::NilPayloadFix::default(),
        })
    };
    let variant = |similar: Option<&str>| {
        Leaf::MissingVariant(MissingVariant {
            name: "circle".to_owned(),
            owner: "Shape".to_owned(),
            similar: near(similar),
        })
    };
    let disagreeing_near_misses = [
        [field(Some("first"), None), field(Some("frisk"), None)],
        [field(None, Some("Index<0>")), field(None, None)],
        [wiring(Some("GreeterComponen")), wiring(None)],
        [redirect(Some("@App.Greeter&")), redirect(None)],
        [variant(Some("Circle")), variant(None)],
    ];
    for leaves in disagreeing_near_misses {
        let helps = helps_of_two_routes(leaves.clone());
        assert!(
            helps.iter().all(|help| !help.starts_with("a ")),
            "{leaves:?} kept {helps:?}"
        );
    }

    // Routes that agree keep the fix, and a call with no import path known names none.
    assert_eq!(
        helps_of_two_routes([derive("HasFields"), derive("HasFields")]),
        vec!["add `#[derive(HasFields)]` to `Shape`".to_owned()]
    );
    assert_eq!(
        helps_of_two_routes([partial("downcast_fields"), partial("downcast_fields")]),
        vec!["call `downcast_fields` in place of `downcast` on an extractor".to_owned()]
    );
}

/// The payload `payload` of the variant `variant` without `HasArea`, under `#[cgp_auto_dispatch]`.
fn payload_without_trait(payload: &str, variant: &str, owner: Option<&str>, local: bool) -> Leaf {
    Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
        payload: payload.to_owned(),
        variant: variant.to_owned(),
        trait_name: "HasArea".to_owned(),
        owner: owner.map(str::to_owned),
        fix: PayloadFix { local },
    })
}

// Property: for all local payloads that lack one dispatched trait, the causes share one `help` that
//   implements the trait for each payload once, and it names the enum when the leaves know it (the
//   error-code catalog's `CGP-E130`).
#[test]
fn local_payloads_without_the_trait_share_one_implement_help() {
    let square = payload_without_trait("Square", "Square", Some("Shape"), true);
    assert_eq!(
        dependency_tree_leaf(&square),
        "[CGP-E130] the payload `Square` of the variant `Square` does not implement `HasArea`"
    );
    let causes = [
        app_cause(square.clone()),
        app_cause(payload_without_trait(
            "Triangle",
            "Triangle",
            Some("Shape"),
            true,
        )),
        app_cause(square),
    ];
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "implement `HasArea` for `Square` and `Triangle`: `#[cgp_auto_dispatch]` implements \
             it for `Shape` by calling each variant's payload"
                .to_owned()
        ]
    );
    let unnamed = payload_without_trait("Box<Expr>", "Neg", None, true);
    assert_eq!(
        fix_help_messages(&[app_cause(unnamed)]),
        vec![
            "implement `HasArea` for `Box<Expr>`: `#[cgp_auto_dispatch]` implements it for the \
             enum by calling each variant's payload"
                .to_owned()
        ]
    );
}

// Property: local payloads of two enums that lack one dispatched trait get one `help` for each
//   enum, which the help names (the error-code catalog's `CGP-E130`).
#[test]
fn local_payloads_of_two_enums_get_a_help_each() {
    let causes = [
        app_cause(payload_without_trait(
            "Square",
            "Square",
            Some("Shape"),
            true,
        )),
        app_cause(payload_without_trait("Red", "Red", Some("Color"), true)),
        app_cause(payload_without_trait(
            "Triangle",
            "Triangle",
            Some("Shape"),
            true,
        )),
    ];
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "implement `HasArea` for `Square` and `Triangle`: `#[cgp_auto_dispatch]` implements \
             it for `Shape` by calling each variant's payload"
                .to_owned(),
            "implement `HasArea` for `Red`: `#[cgp_auto_dispatch]` implements it for `Color` by \
             calling each variant's payload"
                .to_owned(),
        ]
    );
}

fn dispatched_mismatch(owner: &str, dispatch: Option<DispatchMismatchOwner>) -> Leaf {
    Leaf::AssocTypeMismatch(AssocTypeMismatch {
        assoc: "Summary".to_owned(),
        trait_name: "Summarizer".to_owned(),
        owner: owner.to_owned(),
        expected: "String".to_owned(),
        expected_normalized: None,
        actual: "u32".to_owned(),
        component: None,
        dispatch: DispatchMismatchFix(dispatch),
    })
}

// Property: an associated type that a dispatched variant gives differently gets the `help` that
//   dispatch takes the type from the first variant, naming the variant's provider or the payload's
//   impl, and an associated type outside a dispatch gets none (the error-code catalog's
//   `CGP-E116`).
#[test]
fn a_dispatched_variant_type_mismatch_names_what_gives_the_type() {
    assert_eq!(
        fix_help_messages(&[app_cause(dispatched_mismatch(
            "SummarizePen",
            Some(DispatchMismatchOwner::Provider)
        ))]),
        vec![
            "dispatch takes `Summary` from the first variant, so make `SummarizePen` give `String`"
                .to_owned()
        ]
    );
    assert_eq!(
        fix_help_messages(&[app_cause(dispatched_mismatch(
            "Square",
            Some(DispatchMismatchOwner::PayloadImpl)
        ))]),
        vec!["dispatch takes `Summary` from the first variant, so make `Square`'s impl of `Summarizer` give `String`"
            .to_owned()]
    );
    assert!(fix_help_messages(&[app_cause(dispatched_mismatch("Feed", None))]).is_empty());
    // A requirement that projects through the wiring is named by the type it reduces to, since the
    // `help` prescribes an edit.
    let projected = Leaf::AssocTypeMismatch(AssocTypeMismatch {
        assoc: "Summary".to_owned(),
        trait_name: "Summarizer".to_owned(),
        owner: "SummarizePen".to_owned(),
        expected: "Tx<<App as HasDbType>::Db>".to_owned(),
        expected_normalized: Some("Tx<Postgres>".to_owned()),
        actual: "u32".to_owned(),
        component: None,
        dispatch: DispatchMismatchFix(Some(DispatchMismatchOwner::Provider)),
    });
    assert_eq!(
        fix_help_messages(&[app_cause(projected)]),
        vec!["dispatch takes `Summary` from the first variant, so make `SummarizePen` give `Tx<Postgres>`"
            .to_owned()]
    );
}

// Property: for all causes reached by two routes that name different fixes, the fixes that only one
//   route names are dropped, and the `help` that needs none of them stays (`reconcile_fix`'s doc).
#[test]
fn routes_that_disagree_keep_only_the_help_that_needs_no_agreement() {
    use cargo_cgp_error_processing::{BoundFix, BoundHint, NilPayloadFix};
    let wiring = |hint: Option<RoutingHint>| {
        Leaf::MissingWiring(MissingWiring {
            component: "GreeterComponent".to_owned(),
            owner: "App".to_owned(),
            similar: NearMiss::default(),
            routing: RoutingFix(hint),
        })
    };
    // The path holds a reference, so it gets no wiring `help` of its own.
    let redirect = |segment: Option<KeySegment>, variant: Option<&str>| {
        Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@ComputerComponent.&Area.Shape".to_owned(),
            context: "App".to_owned(),
            similar: NearMiss(Some("@ComputerComponent.Shape".to_owned())),
            segment: KeySegmentFix(segment),
            nil_payload: NilPayloadFix {
                nil_key: true,
                variant: variant.map(str::to_owned),
            },
        })
    };
    let segment = KeySegment {
        param: "Code".to_owned(),
        key: "@ComputerComponent.<Code> Code.Shape".to_owned(),
    };
    let similar = "a similar key exists in the wiring of `App`: `@ComputerComponent.Shape`";
    let bound = |hint: Option<BoundHint>| {
        Leaf::Bound(Bound {
            summary: "dyn CanGreet: DynGreeter<App>".to_owned(),
            fix: BoundFix(hint),
        })
    };
    let dyn_field = BoundHint::DynField {
        field: "greeter".to_owned(),
        dyn_trait: "DynGreeter<App>".to_owned(),
        consumer: "CanGreet".to_owned(),
    };
    let cases: [([Leaf; 2], &[&str]); 7] = [
        (
            [wiring(Some(RoutingHint::JoinNamespace)), wiring(None)],
            &["wire `GreeterComponent` to a provider in the wiring of `App`"],
        ),
        (
            [redirect(Some(segment), None), redirect(None, None)],
            &[similar],
        ),
        (
            [redirect(None, Some("Empty")), redirect(None, Some("Unit"))],
            &[similar],
        ),
        (
            [
                payload_without_trait("Square", "Sq", None, true),
                payload_without_trait("Square", "Sq", None, false),
            ],
            &[
                "hold `Square` in a payload struct, as `Sq(Sq)` with `pub struct Sq(pub Square);`, \
               and implement `HasArea` for `Sq`; an impl for `Square` conflicts with the macro's \
               blanket impl",
            ],
        ),
        (
            [
                source_without_kind("ConfigError", true, Some(FormatTrait::Debug), open()),
                source_without_kind("ConfigError", true, Some(FormatTrait::Display), open()),
            ],
            &["implement `core::error::Error` for `ConfigError`"],
        ),
        (
            [
                dispatched_mismatch("Pen", Some(DispatchMismatchOwner::Provider)),
                dispatched_mismatch("Pen", Some(DispatchMismatchOwner::PayloadImpl)),
            ],
            &[],
        ),
        ([bound(Some(dyn_field)), bound(None)], &[]),
    ];
    for (leaves, helps) in cases {
        let case = format!("{leaves:?}");
        assert_eq!(helps_of_two_routes(leaves), helps, "helps for {case}");
    }
}

fn nil_entry(variant: Option<&str>) -> Leaf {
    let mut leaf = Leaf::MissingRedirectWiring(MissingRedirectWiring {
        path: "@EncoderComponent.Nil".to_owned(),
        context: "App".to_owned(),
        similar: NearMiss::default(),
        segment: KeySegmentFix::default(),
        nil_payload: cargo_cgp_error_processing::NilPayloadFix {
            nil_key: true,
            variant: None,
        },
    });
    if let Some(variant) = variant {
        leaf.below_fieldless_variant(variant);
    }
    leaf
}

// Property: a missing `Nil` entry below a dispatch step to a fieldless variant gets the `help`
//   that names the variant and `Nil`'s import before the wiring `help`, a `Nil` entry outside such
//   a step gets the wiring `help` alone, and a path that does not end in `Nil` takes no variant
//   (the error-code catalog's `CGP-E113`).
#[test]
fn a_fieldless_variant_names_its_nil_payload() {
    let wire = "wire `@EncoderComponent.Nil` to a provider in the wiring of `App`".to_owned();
    assert_eq!(
        fix_help_messages(&[app_cause(nil_entry(Some("Empty")))]),
        vec![
            "the variant `Empty` has no fields, so it dispatches its payload as `Nil`, which `use cgp::core::field::types::Nil;` imports"
                .to_owned(),
            wire.clone(),
        ]
    );
    assert_eq!(fix_help_messages(&[app_cause(nil_entry(None))]), vec![wire]);
    let mut other = Leaf::MissingRedirectWiring(MissingRedirectWiring {
        path: "@EncoderComponent.Text".to_owned(),
        context: "App".to_owned(),
        similar: NearMiss::default(),
        segment: KeySegmentFix::default(),
        nil_payload: cargo_cgp_error_processing::NilPayloadFix::default(),
    });
    other.below_fieldless_variant("Empty");
    assert_eq!(
        fix_help_messages(&[app_cause(other)]),
        vec!["wire `@EncoderComponent.Text` to a provider in the wiring of `App`".to_owned()]
    );
}

fn dyn_bound(hint: cargo_cgp_error_processing::BoundHint) -> Leaf {
    Leaf::Bound(Bound {
        summary: "dyn CanGreet: DynGreeter<App>".to_owned(),
        fix: cargo_cgp_error_processing::BoundFix(Some(hint)),
    })
}

// Property: a `UseDyn` component's bound on its field's value gets the `help` that names the
//   generated trait the field must hold, or on a partial context the `help` that dyn providers are
//   not supported there, and an ordinary bound without the hint gets none (the error-code catalog's
//   `CGP-E117`).
#[test]
fn a_use_dyn_field_bound_names_what_the_field_must_hold() {
    use cargo_cgp_error_processing::{BoundFix, BoundHint, PartialValue};
    assert_eq!(
        fix_help_messages(&[app_cause(dyn_bound(BoundHint::DynField {
            field: "greeter".to_owned(),
            dyn_trait: "DynGreeter<App>".to_owned(),
            consumer: "CanGreet".to_owned(),
        }))]),
        vec!["the field `greeter` must hold `dyn DynGreeter<App>`, the trait `#[derive_dyn]` generates for `CanGreet`"
            .to_owned()]
    );
    let builder = PartialValue {
        kind: PartialKind::Builder,
        target: "Service".to_owned(),
        marked: vec!["greeter".to_owned()],
        optional: Vec::new(),
    };
    assert_eq!(
        fix_help_messages(&[app_cause(dyn_bound(BoundHint::DynOnPartial { context: builder }))]),
        vec!["dyn providers are not supported on a partial context, such as the builder of `Service` with `greeter` set"
            .to_owned()]
    );
    let plain = Leaf::Bound(Bound {
        summary: "f64: Eq".to_owned(),
        fix: BoundFix::default(),
    });
    assert!(fix_help_messages(&[app_cause(plain)]).is_empty());
}
