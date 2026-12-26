//! The `help`s of the causes in a context's wiring, merged for each owner.

use cargo_cgp_wiring::{
    KeySegment, MissingDispatchEntry, MissingRedirectWiring, MissingRedirectWiringFix,
    MissingWiring, MissingWiringFix, NilPayloadFix, RoutingHint,
};

use super::support::{Leaf, app_cause, below_fieldless_variant, fix_help_messages};

// Property: missing wiring on one context shares one `help`, naming each key (`merge_helps`'s doc).
#[test]
fn missing_wiring_on_one_context_shares_one_help() {
    let wiring = |component: &str| {
        Leaf::MissingWiring(MissingWiring {
            component: component.to_owned(),
            owner: "App".to_owned(),
            fix: MissingWiringFix::default(),
        })
    };
    let causes = [
        app_cause(wiring("FooComponent")),
        app_cause(Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@app.BarComponent".to_owned(),
            context: "App".to_owned(),
            fix: MissingRedirectWiringFix::default(),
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
            fix: MissingWiringFix {
                routing: Some(hint),
                ..MissingWiringFix::default()
            },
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
        fix: MissingRedirectWiringFix {
            similar: Some("@ComputerComponent.Shape".to_owned()),
            segment: Some(KeySegment {
                param: "Code".to_owned(),
                key: "@ComputerComponent.<Code> Code.Shape".to_owned(),
            }),
            ..MissingRedirectWiringFix::default()
        },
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

// Property: missing entries share one `help` per table (`merge_helps`'s doc).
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

// Property: a key holding a reference or an erased lifetime gets no `help`, since it cannot be
//   pasted, while a `Symbol!` character that spells `'_'` is no lifetime (the error-code catalog's
//   `CGP-E113`).
#[test]
fn a_key_holding_a_reference_gets_no_help() {
    // The lifetime is erased, so the key cannot be pasted as written.
    let causes = [
        app_cause(Leaf::MissingWiring(MissingWiring {
            component: "ReaderComponent<'_>".to_owned(),
            owner: "App".to_owned(),
            fix: MissingWiringFix::default(),
        })),
        app_cause(Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@ItemEncoderComponent.&u64".to_owned(),
            context: "App".to_owned(),
            fix: MissingRedirectWiringFix::default(),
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
            fix: MissingRedirectWiringFix::default(),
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

fn nil_entry(variant: Option<&str>) -> Leaf {
    let mut leaf = Leaf::MissingRedirectWiring(MissingRedirectWiring {
        path: "@EncoderComponent.Nil".to_owned(),
        context: "App".to_owned(),
        fix: MissingRedirectWiringFix {
            nil_payload: NilPayloadFix {
                nil_key: true,
                variant: None,
            },
            ..MissingRedirectWiringFix::default()
        },
    });
    if let Some(variant) = variant {
        below_fieldless_variant(&mut leaf, variant);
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
        fix: MissingRedirectWiringFix::default(),
    });
    below_fieldless_variant(&mut other, "Empty");
    assert_eq!(
        fix_help_messages(&[app_cause(other)]),
        vec!["wire `@EncoderComponent.Text` to a provider in the wiring of `App`".to_owned()]
    );
}
