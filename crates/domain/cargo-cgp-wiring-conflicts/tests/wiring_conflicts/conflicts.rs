//! Tests for the duplicate-key wiring-conflict wording.
//!
//! Each shape's header is a pure function over its rustc-free model, so it is driven directly over
//! hand-built conflicts, with no compiler, no diagnostic wrapper. The decision fills the same
//! models in from the facts of a program. Each shape carries its own `[CGP-E0xx]` code, and an
//! `@`-path renders in bare notation (no `Path!(…)` wrapper).

use cargo_cgp_plan::{ClassHelper as _, ClassPlanner as _};
use cargo_cgp_wiring_conflicts::{
    DuplicateRedirect, DuplicateWiring, HelpRedirectCollision, MultipleNamespaces,
    OverlappingWiring, PlanDuplicateRedirect, PlanDuplicateWiring, PlanMultipleNamespaces,
    PlanOverlappingWiring, PlanRedirectCollision, RedirectCollision,
};
use cargo_cgp_wiring_key::WiringKey;

#[test]
fn duplicate_component_key() {
    let conflict = DuplicateWiring {
        context: "Person".to_owned(),
        key: WiringKey::Component("GreeterComponent".to_owned()),
    };
    assert_eq!(
        PlanDuplicateWiring::plan_class(&(), &conflict).header,
        "[CGP-E010] conflicting wiring: `Person` wires component `GreeterComponent` twice",
    );
}

#[test]
fn duplicate_path_key() {
    let conflict = DuplicateWiring {
        context: "App".to_owned(),
        key: WiringKey::Path("@cgp.core.error.ErrorTypeProviderComponent".to_owned()),
    };
    assert_eq!(
        PlanDuplicateWiring::plan_class(&(), &conflict).header,
        "[CGP-E010] conflicting wiring: `App` wires `@cgp.core.error.ErrorTypeProviderComponent` twice",
    );
}

#[test]
fn duplicate_type_key() {
    // A per-type default's key names a type, not a component, so it is worded as one.
    let conflict = DuplicateWiring {
        context: "DefaultImpls1<ShowImplComponent>".to_owned(),
        key: WiringKey::Type("String".to_owned()),
    };
    assert_eq!(
        PlanDuplicateWiring::plan_class(&(), &conflict).header,
        "[CGP-E010] conflicting wiring: `DefaultImpls1<ShowImplComponent>` wires type `String` twice",
    );
}

#[test]
fn overlap_bare_component_over_namespace() {
    let conflict = OverlappingWiring {
        context: "App".to_owned(),
        conflicting: WiringKey::Component("ErrorTypeProviderComponent".to_owned()),
        first: WiringKey::Blanket("DefaultNamespace".to_owned()),
    };
    assert_eq!(
        PlanOverlappingWiring::plan_class(&(), &conflict).header,
        "[CGP-E011] conflicting wiring: `App` wires component `ErrorTypeProviderComponent`, which `DefaultNamespace` already covers",
    );
}

#[test]
fn overlap_path_over_namespace() {
    let conflict = OverlappingWiring {
        context: "App".to_owned(),
        conflicting: WiringKey::Path("@app.GreeterComponent".to_owned()),
        first: WiringKey::Blanket("AppNamespace".to_owned()),
    };
    assert_eq!(
        PlanOverlappingWiring::plan_class(&(), &conflict).header,
        "[CGP-E011] conflicting wiring: `App` wires `@app.GreeterComponent`, which `AppNamespace` already covers",
    );
}

#[test]
fn overlap_path_prefix_of_path() {
    let conflict = OverlappingWiring {
        context: "App".to_owned(),
        conflicting: WiringKey::Path(
            "@cgp.core.error.ErrorTypeProviderComponent.String".to_owned(),
        ),
        first: WiringKey::Path("@cgp.core.error.ErrorTypeProviderComponent".to_owned()),
    };
    assert_eq!(
        PlanOverlappingWiring::plan_class(&(), &conflict).header,
        "[CGP-E011] conflicting wiring: `App` wires `@cgp.core.error.ErrorTypeProviderComponent.String`, which `@cgp.core.error.ErrorTypeProviderComponent` already covers",
    );
}

#[test]
fn multiple_namespaces() {
    // A namespace join plus a bare-key `for` loop, or two namespace joins: two blanket forwardings
    // over every key. `namespace` desugars to a bare-key `for`, so the two shapes coincide.
    let conflict = MultipleNamespaces {
        context: "App".to_owned(),
        first: "DefaultNamespace".to_owned(),
        second: "GreeterTable".to_owned(),
    };
    assert_eq!(
        PlanMultipleNamespaces::plan_class(&(), &conflict).header,
        "[CGP-E012] conflicting wiring: `App` joins both `DefaultNamespace` and `GreeterTable`, but a target type in `delegate_components!` can join only one namespace",
    );
}

// Property: a redirect collision names its subject, the key it wires directly, and the path that
//   redirects it, with the fix in a `help` naming the written provider at that path (the error-code
//   catalog's `CGP-E013`). The subject may be a context or a namespace binding a key its parent
//   redirects; the wording is the same for both.
#[test]
fn redirect_collides_with_direct_wiring() {
    // The fix moves to a `help`, keeping the header a single short sentence.
    let conflict = RedirectCollision {
        context: "Person".to_owned(),
        key: WiringKey::Component("GreeterComponent".to_owned()),
        path: "@GreeterComponent".to_owned(),
        provider: Some("GreetHello".to_owned()),
        params: Vec::new(),
    };
    assert_eq!(
        PlanRedirectCollision::plan_class(&(), &conflict).header,
        "[CGP-E013] conflicting wiring: `Person` wires component `GreeterComponent` directly, but it is redirected to `@GreeterComponent`",
    );
    assert_eq!(
        HelpRedirectCollision::class_helps(&(), &conflict),
        ["wire the provider `GreetHello` with the key `@GreeterComponent`"],
    );
}

#[test]
fn redirect_of_generic_component_names_a_generic_key() {
    // The redirect appends the component's parameters to the path, so wiring the provider at the
    // bare path would never be looked up; a generic segment per parameter serves every value the
    // direct entry served.
    let conflict = RedirectCollision {
        context: "App".to_owned(),
        key: WiringKey::Component("AreaCalculatorComponent".to_owned()),
        path: "@AreaCalculatorComponent".to_owned(),
        provider: Some("UseDelegate<AreaTable>".to_owned()),
        params: vec!["Shape".to_owned()],
    };
    assert_eq!(
        HelpRedirectCollision::class_helps(&(), &conflict),
        ["wire the provider `UseDelegate<AreaTable>` with the key \
             `@AreaCalculatorComponent.<Shape> Shape`"],
    );

    let conflict = RedirectCollision {
        context: "App".to_owned(),
        key: WiringKey::Component("PairComponent".to_owned()),
        path: "@PairComponent".to_owned(),
        provider: Some("PairProvider".to_owned()),
        params: vec!["A".to_owned(), "B".to_owned()],
    };
    assert_eq!(
        HelpRedirectCollision::class_helps(&(), &conflict),
        ["wire the provider `PairProvider` with the key `@PairComponent.<A, B> A.B`"],
    );

    // With no provider a reader wrote, there is nothing to wire under the key.
    let conflict = RedirectCollision {
        context: "App".to_owned(),
        key: WiringKey::Component("PairComponent".to_owned()),
        path: "@PairComponent".to_owned(),
        provider: None,
        params: vec!["A".to_owned(), "B".to_owned()],
    };
    assert!(HelpRedirectCollision::class_helps(&(), &conflict).is_empty());
}

#[test]
fn redirect_without_a_written_provider_has_no_help() {
    let conflict = RedirectCollision {
        context: "App".to_owned(),
        key: WiringKey::Component("GreeterComponent".to_owned()),
        path: "@GreeterComponent".to_owned(),
        provider: None,
        params: Vec::new(),
    };
    assert!(HelpRedirectCollision::class_helps(&(), &conflict).is_empty());
}

#[test]
fn duplicate_redirect_to_different_paths() {
    let conflict = DuplicateRedirect {
        context: "App".to_owned(),
        key: WiringKey::Component("FooComponent".to_owned()),
        first_path: "@app.foo".to_owned(),
        second_path: "@app.bar".to_owned(),
    };
    assert_eq!(
        PlanDuplicateRedirect::plan_class(&(), &conflict).header,
        "[CGP-E014] conflicting wiring: `App` redirects component `FooComponent` twice, to `@app.foo` and to `@app.bar`",
    );
}

#[test]
fn duplicate_redirect_to_same_path() {
    let conflict = DuplicateRedirect {
        context: "Person".to_owned(),
        key: WiringKey::Component("GreeterComponent".to_owned()),
        first_path: "@GreeterComponent".to_owned(),
        second_path: "@GreeterComponent".to_owned(),
    };
    assert_eq!(
        PlanDuplicateRedirect::plan_class(&(), &conflict).header,
        "[CGP-E014] conflicting wiring: `Person` redirects component `GreeterComponent` twice, both times to `@GreeterComponent`",
    );
}

/// Each kind of key.
fn keys() -> [WiringKey; 4] {
    [
        WiringKey::Component("GreeterComponent".to_owned()),
        WiringKey::Type("String".to_owned()),
        WiringKey::Path("@app.greeter".to_owned()),
        WiringKey::Blanket("AppNamespace".to_owned()),
    ]
}

// Property: a key wired twice is worded by its kind: a component and a type with their noun, a path
//   by its notation alone, and a blanket forwarding as every key that it covers (`WiringKey`'s
//   doc).
#[test]
fn a_key_wired_twice_is_worded_by_its_kind() {
    let headers = keys().map(|key| {
        PlanDuplicateWiring::plan_class(
            &(),
            &DuplicateWiring {
                context: "App".to_owned(),
                key,
            },
        )
        .header
    });
    let wired = |key: &str| format!("[CGP-E010] conflicting wiring: `App` wires {key} twice");
    assert_eq!(
        headers,
        [
            wired("component `GreeterComponent`"),
            wired("type `String`"),
            wired("`@app.greeter`"),
            wired("every key forwarded through `AppNamespace`"),
        ]
    );
}

// Property: for all pairs of overlapping keys, the entry that collides and the entry that covers it
//   are each worded by the kind of their own key. A blanket forwarding collides at one key that
//   goes through it, and covers as the namespace itself.
#[test]
fn each_overlapping_key_is_worded_by_its_own_kind() {
    let conflicting = [
        "component `GreeterComponent`",
        "type `String`",
        "`@app.greeter`",
        "a key through `AppNamespace`",
    ];
    let first = [
        "component `GreeterComponent`",
        "type `String`",
        "`@app.greeter`",
        "`AppNamespace`",
    ];
    for (key, collides) in keys().into_iter().zip(conflicting) {
        for (other, covers) in keys().into_iter().zip(first) {
            assert_eq!(
                PlanOverlappingWiring::plan_class(
                    &(),
                    &OverlappingWiring {
                        context: "App".to_owned(),
                        conflicting: key.clone(),
                        first: other,
                    }
                )
                .header,
                format!(
                    "[CGP-E011] conflicting wiring: `App` wires {collides}, which {covers} already \
                     covers"
                )
            );
        }
    }
}
