//! The `help`s of the causes in a context's wiring, merged for each owner.

use cargo_cgp_wiring::{
    MissingRedirectWiring, MissingRedirectWiringFix, MissingWiring, MissingWiringFix,
    NilPayloadFix, RoutingHint, TypeStatement, UnboundType,
};

use super::support::{Leaf, app_cause, below_fieldless_variant, fix_help_messages};

// Property: missing wiring on one context shares one `help`, naming each key (`merge_helps`'s doc).
#[test]
fn missing_wiring_on_one_context_shares_one_help() {
    let wiring = |component: &str| {
        Leaf::MissingWiring(MissingWiring {
            component: component.to_owned(),
            owner: "App".to_owned(),
            abstract_type: None,
            fix: MissingWiringFix::default(),
        })
    };
    let causes = [
        app_cause(wiring("FooComponent")),
        app_cause(Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@app.BarComponent".to_owned(),
            context: "App".to_owned(),
            abstract_type: None,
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
            abstract_type: None,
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
    assert_eq!(
        fix_help_messages(&[app_cause(wiring("ErrorRaiserComponent", RoutingHint::Open))])[0],
        "add `open ErrorRaiserComponent;` to the wiring of `App`, before its entries"
    );
}

// Property: a missing path with a near miss names it as the similar key, whatever the two differ
//   in, before the wiring help (the error-code catalog's `CGP-E113`).
// Concern: a near miss without a parameter's segment could be written with a generic one, which can
//   overlap another entry.
// Handled: the help only names the key.
#[test]
fn a_near_miss_of_a_path_is_named_as_a_similar_key() {
    let leaf = Leaf::MissingRedirectWiring(MissingRedirectWiring {
        path: "@ComputerComponent.Area.Shape".to_owned(),
        context: "App".to_owned(),
        abstract_type: None,
        fix: MissingRedirectWiringFix {
            similar: Some("@ComputerComponent.Shape".to_owned()),
            ..MissingRedirectWiringFix::default()
        },
    });
    assert_eq!(
        fix_help_messages(&[app_cause(leaf)]),
        vec![
            "a similar key exists in the wiring of `App`: `@ComputerComponent.Shape`".to_owned(),
            "wire `@ComputerComponent.Area.Shape` to a provider in the wiring of `App`".to_owned(),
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
            abstract_type: None,
            fix: MissingWiringFix::default(),
        })),
        app_cause(Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@ItemEncoderComponent.&u64".to_owned(),
            context: "App".to_owned(),
            abstract_type: None,
            fix: MissingRedirectWiringFix::default(),
        })),
    ];
    assert!(fix_help_messages(&causes).is_empty());

    // An erased lifetime argument cannot be pasted either, while a `'_'` spelled out in a
    // `Symbol!` is a character of the key, which reads as written once resugared.
    let causes = [
        app_cause(Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@ItemEncoderComponent.Wrap<'_>".to_owned(),
            context: "App".to_owned(),
            abstract_type: None,
            fix: MissingRedirectWiringFix::default(),
        })),
        app_cause(Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "PathCons<Symbol<3, Chars<'a', Chars<'_', Chars<'b', Nil>>>>, Nil>".to_owned(),
            context: "App".to_owned(),
            abstract_type: None,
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
        abstract_type: None,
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
        abstract_type: None,
        fix: MissingRedirectWiringFix::default(),
    });
    below_fieldless_variant(&mut other, "Empty");
    assert_eq!(
        fix_help_messages(&[app_cause(other)]),
        vec!["wire `@EncoderComponent.Text` to a provider in the wiring of `App`".to_owned()]
    );
}

/// The abstract type `name` that `App` does not bind, with the statement on `key`.
fn unbound(name: &str, key: &str, import: Option<&str>) -> Leaf {
    Leaf::MissingWiring(MissingWiring {
        component: format!("{name}TypeProviderComponent"),
        owner: "App".to_owned(),
        abstract_type: Some(UnboundType {
            name: name.to_owned(),
            trait_name: format!("Has{name}Type"),
        }),
        fix: MissingWiringFix {
            statement: Some(TypeStatement {
                key: key.to_owned(),
                import: import.map(str::to_owned),
            }),
            ..MissingWiringFix::default()
        },
    })
}

// Property: an unbound type gets the statement that binds it in place of an entry, with the import
//   that it needs in front. Several types on one context share one help, which names each import
//   once, and a component beside them keeps its own.
// Concern: the macro refuses a statement after an entry, with a parse error that does not say why.
// Handled: the help says that the statement stands before the entries, as the one on `open` does.
#[test]
fn unbound_types_share_one_help_with_their_imports() {
    let scalar = || unbound("Scalar", "Scalar", Some("crate::keys::Scalar"));
    let helps = |leaves: Vec<Leaf>| {
        fix_help_messages(&leaves.into_iter().map(app_cause).collect::<Vec<_>>())
    };
    assert_eq!(
        helps(vec![scalar()]),
        [
            "import `crate::keys::Scalar`, and write `type Scalar = ..;` in the wiring of `App`, \
          before its entries"
        ]
    );
    assert_eq!(
        helps(vec![unbound("Unit", "Length", None)]),
        ["write `type Length = ..;` in the wiring of `App`, before its entries"]
    );
    let other = Leaf::MissingWiring(MissingWiring {
        component: "GreeterComponent".to_owned(),
        owner: "App".to_owned(),
        abstract_type: None,
        fix: MissingWiringFix::default(),
    });
    assert_eq!(
        helps(vec![scalar(), other, unbound("Unit", "Length", None)]),
        [
            "import `crate::keys::Scalar`, and write `type Scalar = ..;` and `type Length = ..;` \
             in the wiring of `App`, before its entries",
            "wire `GreeterComponent` to a provider in the wiring of `App`",
        ]
    );
    let label = |path: &str| unbound("Label", path, Some("crate::keys::Label"));
    assert_eq!(
        helps(vec![label("@Label.u32"), label("@Label.u64")]),
        [
            "import `crate::keys::Label`, and write `type @Label.u32 = ..;` and \
          `type @Label.u64 = ..;` in the wiring of `App`, before its entries"
        ]
    );
}

// Concern: two types of one name need two imports of one name, and would share one statement. The
//   advice to write both imports fails to compile.
// Handled: the help asks for different names, and leaves the statements to the program.
#[test]
fn two_types_of_one_name_are_imported_under_different_names() {
    let causes = ["crate::a::Scalar", "crate::b::Scalar"]
        .map(|path| app_cause(unbound("Scalar", "Scalar", Some(path))));
    assert_eq!(
        fix_help_messages(&causes),
        [
            "import `crate::a::Scalar` and `crate::b::Scalar` under different names, and write a \
          `type` statement for each type in the wiring of `App`, before its entries"
        ]
    );
}

// Property: a statement whose key cannot be written as it prints gives no help, and no advice to
//   write an entry either (the error-code catalog's `CGP-E113`).
#[test]
fn a_statement_on_a_key_with_a_reference_gets_no_help() {
    let cause = app_cause(unbound("Label", "@Label.&u32", Some("crate::keys::Label")));
    assert!(fix_help_messages(&[cause]).is_empty());
}
