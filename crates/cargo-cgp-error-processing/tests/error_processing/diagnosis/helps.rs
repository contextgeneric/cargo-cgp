//! The `help` lines a plan attaches: the fix each kind of cause calls for, merged per owner.

use cargo_cgp_bounds::DispatchMismatchOwner;
use cargo_cgp_data::SuggestedCall;
use cargo_cgp_error_processing::{ErrorKindFix, ErrorRoute, FormatTrait, PayloadFix};
use cargo_cgp_fields::FieldFix;
use cargo_cgp_partial::PartialKind;
use cargo_cgp_providers::{Adapter, CoreProviderHint, ProvidedComponent};
use cargo_cgp_wiring::{KeySegment, RoutingHint};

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

// Property: mixed causes get one `help` per kind and owner, in the order the causes are listed, and
//   an ordinary bound, a non-provider without a confirmed fix, and a provider for other arguments
//   add none (`merge_helps`'s doc).
#[test]
fn mixed_causes_get_one_help_per_kind_in_cause_order() {
    let causes = [
        app_cause(Leaf::MissingWiring(MissingWiring {
            component: "FooComponent".to_owned(),
            owner: "App".to_owned(),
            fix: MissingWiringFix::default(),
        })),
        app_cause(typed_missing_field("name", "App", Some("String"))),
        app_cause(field_leaf("width", "Rectangle", FieldIssue::Present)),
        app_cause(Leaf::Bound(Bound {
            summary: "f64: Eq".to_owned(),
            fix: None,
        })),
        app_cause(Leaf::NotAProvider(NotAProvider {
            provider: "Request".to_owned(),
            provider_trait: "Handler".to_owned(),
            fix: NotAProviderFix::default(),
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

// Property: a near miss comes before its cause's fix (`CanHelpCause::cause_helps`'s doc). The
//   wiring cause's fix merges into the help the path cause opened, so its near miss moves ahead of
//   that merged help rather than after it.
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
        fix: MissingRedirectWiringFix {
            similar: Some("@App.GreeterComponent".to_owned()),
            ..MissingRedirectWiringFix::default()
        },
    });
    let wiring = Leaf::MissingWiring(MissingWiring {
        component: "GreeterComponent".to_owned(),
        owner: "App".to_owned(),
        fix: MissingWiringFix {
            similar: Some("@app.GreeterComponent".to_owned()),
            ..MissingWiringFix::default()
        },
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
    let causes = LeafCx.from_sub_chains([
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
            fix: NotAProviderFix {
                provides: vec![ProvidedComponent {
                    provider_trait: "Farewell".to_owned(),
                    component: component.to_owned(),
                }],
                ..NotAProviderFix::default()
            },
        })
    };
    let derive = |derive: &str| {
        Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
            owner: "Shape".to_owned(),
            trait_name: "HasFields".to_owned(),
            derive: Some(derive.to_owned()),
        })
    };
    let delegate = |provider: &str| {
        Leaf::WiringWithoutProviderFor(WiringWithoutProviderFor {
            component: "GreeterComponent".to_owned(),
            owner: "App".to_owned(),
            delegate: Some(provider.to_owned()),
        })
    };
    let call = |method: &str, replaces: Option<&str>| {
        Some(SuggestedCall {
            method: method.to_owned(),
            replaces: replaces.map(str::to_owned),
            trait_path: None,
        })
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
    let near = |name: Option<&str>| name.map(str::to_owned);
    let wiring = |similar: Option<&str>| {
        Leaf::MissingWiring(MissingWiring {
            component: "GreeterComponent".to_owned(),
            owner: "App".to_owned(),
            fix: MissingWiringFix {
                similar: near(similar),
                ..MissingWiringFix::default()
            },
        })
    };
    let redirect = |similar: Option<&str>| {
        Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@app.Greeter&".to_owned(),
            context: "App".to_owned(),
            fix: MissingRedirectWiringFix {
                similar: near(similar),
                ..MissingRedirectWiringFix::default()
            },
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
        dispatch,
    })
}

// Property: for all causes reached by two routes that name different fixes, the fixes that only one
//   route names are dropped, and the `help` that needs none of them stays (`CanReconcileCause`'s
//   doc).
#[test]
fn routes_that_disagree_keep_only_the_help_that_needs_no_agreement() {
    use cargo_cgp_bounds::BoundHint;
    use cargo_cgp_wiring::NilPayloadFix;
    let wiring = |hint: Option<RoutingHint>| {
        Leaf::MissingWiring(MissingWiring {
            component: "GreeterComponent".to_owned(),
            owner: "App".to_owned(),
            fix: MissingWiringFix {
                routing: hint,
                ..MissingWiringFix::default()
            },
        })
    };
    // The path holds a reference, so it gets no wiring `help` of its own.
    let redirect = |segment: Option<KeySegment>, variant: Option<&str>| {
        Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@ComputerComponent.&Area.Shape".to_owned(),
            context: "App".to_owned(),
            fix: MissingRedirectWiringFix {
                similar: Some("@ComputerComponent.Shape".to_owned()),
                segment,
                nil_payload: NilPayloadFix {
                    nil_key: true,
                    variant: variant.map(str::to_owned),
                },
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
            fix: hint,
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
