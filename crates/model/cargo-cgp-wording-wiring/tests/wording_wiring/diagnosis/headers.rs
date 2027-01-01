//! The headline a plan chooses: the class that the anchor decides, or rustc's own, and which lead
//! the note keeps.

use super::*;

/// The lead is dropped by whether the *header* states the leaf, not by the leaf's kind. Under a
/// header that names something else (as the emitter's coalesced block produces, listing the
/// affected consumers), a mismatch keeps its lead, since that is then the only place above the tree
/// where the cause appears.
// Property: the note keeps its `root cause:` lead whenever the header does not state the leaf, so a
//   mismatch under a header naming something else keeps it.
#[test]
fn keeps_a_mismatch_lead_under_a_header_that_does_not_state_it() {
    for leaf in [
        Leaf::FieldTypeMismatch(FieldTypeMismatch {
            name: "height".to_owned(),
            owner: "Rectangle".to_owned(),
            expected: "f64".to_owned(),
            expected_normalized: None,
            actual: "i32".to_owned(),
        }),
        Leaf::AssocTypeMismatch(AssocTypeMismatch {
            assoc: "Error".to_owned(),
            trait_name: "HasErrorType".to_owned(),
            owner: "App".to_owned(),
            expected: "AppError".to_owned(),
            expected_normalized: None,
            actual: "String".to_owned(),
            component: Some("ErrorTypeProviderComponent".to_owned()),
            dispatch: None,
        }),
    ] {
        let cause = one_path(leaf.clone(), vec![consumer("CanGreet", "App")]);
        let note = &cause_notes(std::slice::from_ref(&cause), None)[0];
        assert!(
            note.starts_with("root cause: ["),
            "expected a kept lead for {leaf:?}, got: {note}"
        );
    }
}

// Property: an ordinary bound keeps rustc's header, and the note drops the lead that header already
//   states (the error-code catalog's `CGP-E117`).
#[test]
fn keeps_an_ordinary_bound_header_and_drops_the_repeated_lead() {
    let leaf = Leaf::Bound(Bound {
        summary: "f64: std::cmp::Eq".to_owned(),
        fix: None,
    });
    let cause = one_path(leaf, vec![consumer("CanCalculateArea", "Rectangle")]);
    let path = cause.paths[0].clone();
    let resolved = cgp_resolved("Rectangle", &["CanCalculateArea"], vec![cause]);
    let plan = plan_resolved(
        DiagKind::Check,
        Some("the trait bound `f64: std::cmp::Eq` is not satisfied"),
        &resolved,
        &empty_names(),
    );
    // Not a CGP class, so rustc's own header is kept…
    assert_eq!(plan.header, None);
    // …and the note drops its `root cause:` lead, since the kept header already states the bound.
    assert_eq!(
        notes(&plan),
        vec![format!(
            "this is required through the dependency chain:\n{}",
            indent2(&render_path(&path))
        )]
    );
}

// Property: a kept ordinary-bound header writes an empty CGP list as `Product![]`, as its leaf does
//   (the error-code catalog's `CGP-E117`).
#[test]
fn an_ordinary_bound_header_writes_an_empty_list_as_the_leaf_does() {
    // rustc prints CGP's empty list as `Nil`; the leaf, which knows the type, writes `Product![]`.
    // The header still restates the leaf, so it takes the leaf's wording in rustc's sentence,
    // uncoded.
    let leaf = Leaf::Bound(Bound {
        summary: "Product![]: PickFirst".to_owned(),
        fix: None,
    });
    let cause = one_path(leaf, vec![consumer("CanGreet", "App")]);
    let path = cause.paths[0].clone();
    let resolved = cgp_resolved("App", &["CanGreet"], vec![cause]);
    let plan = plan_resolved(
        DiagKind::Check,
        Some("the trait bound `Nil: PickFirst` is not satisfied"),
        &resolved,
        &empty_names(),
    );
    assert_eq!(
        plan.header.as_deref(),
        Some("the trait bound `Product![]: PickFirst` is not satisfied")
    );
    assert!(!plan.coalesces());
    assert_eq!(
        notes(&plan),
        vec![format!(
            "this is required through the dependency chain:\n{}",
            indent2(&render_path(&path))
        )]
    );
}

// Property: a kept ordinary-bound header writes an empty CGP sum as `Sum![]`, as its leaf does (the
//   doc of `bound_leaf`).
#[test]
fn an_ordinary_bound_header_writes_an_empty_sum_as_the_leaf_does() {
    let leaf = Leaf::Bound(Bound {
        summary: "Sum![]: PickFirst".to_owned(),
        fix: None,
    });
    let cause = one_path(leaf, vec![consumer("CanGreet", "App")]);
    let resolved = cgp_resolved("App", &["CanGreet"], vec![cause]);
    let plan = plan_resolved(
        DiagKind::Check,
        Some("the trait bound `Void: PickFirst` is not satisfied"),
        &resolved,
        &empty_names(),
    );
    assert_eq!(
        plan.header.as_deref(),
        Some("the trait bound `Sum![]: PickFirst` is not satisfied")
    );
}

// Property: rustc's header is kept for each bound that states the leaf, with the lifetimes and the
//   path that rustc writes, and the note drops the lead that it states. The object lifetime alone
//   gives way to the leaf's wording (the doc of `bound_leaf`).
#[test]
fn an_ordinary_bound_header_keeps_the_lifetimes_that_the_leaf_lacks() {
    for (bound, summary, header) in [
        ("&'static u8: Shown", "&u8: Shown", None),
        ("for<'x> Wrap<'x>: Shown", "Wrap<'_>: Shown", None),
        ("u8: serde::Serialize", "u8: Serialize", None),
        (
            "Box<(dyn Shown + 'static)>: Clone",
            "Box<dyn Shown>: Clone",
            Some("the trait bound `Box<dyn Shown>: Clone` is not satisfied"),
        ),
    ] {
        let leaf = Leaf::Bound(Bound {
            summary: summary.to_owned(),
            fix: None,
        });
        let cause = one_path(leaf.clone(), vec![consumer("CanGreet", "App")]);
        let resolved = cgp_resolved("App", &["CanGreet"], vec![cause]);
        let plan = plan_resolved(
            DiagKind::Check,
            Some(&format!("the trait bound `{bound}` is not satisfied")),
            &resolved,
            &empty_names(),
        );
        assert_eq!(plan.header.as_deref(), header, "{bound}");
        assert_eq!(plan.note.header_leaf, Some(leaf), "{bound}");
    }
}

// Property: rustc's header is kept, and the note drops its lead, exactly when the only cause is an
//   ordinary bound that one of rustc's notes says to be required above the header's bound (the doc
//   of `bound_above_headline`).
// Concern: a header above the cause, or one on another cause, would hide what is missing.
// Handled: only a note leads from the header to the cause, and several causes keep their count.
#[test]
fn a_header_below_the_only_bound_is_kept() {
    let into = || {
        Leaf::Bound(Bound {
            summary: "Dollars: Into<Cents>".to_owned(),
            fix: None,
        })
    };
    let wiring = || {
        Leaf::MissingWiring(MissingWiring {
            component: "CentsStorerComponent".to_owned(),
            owner: "App".to_owned(),
            abstract_type: None,
            fix: MissingWiringFix::default(),
        })
    };
    let to_cause = "required for `Dollars` to implement `Into<Cents>`";
    let to_other = "required for `Dollars` to implement `Into<Euros>`";
    let to_provider = "required for `Store` to implement `IsProviderFor<StorerComponent, App>`";
    for (notes, leaves, kept) in [
        (vec![to_cause, to_provider], vec![into()], true),
        (vec![to_provider], vec![into()], false),
        (vec![to_other, to_provider], vec![into()], false),
        (vec![to_cause, to_provider], vec![into(), wiring()], false),
        (vec![to_cause, to_provider], vec![wiring()], false),
    ] {
        let causes = leaves
            .into_iter()
            .map(|leaf| one_path(leaf, vec![consumer("CanStore", "App")]))
            .collect();
        let resolved = cgp_resolved("App", &["CanStore"], causes);
        let names = empty_names();
        let plan = NamesCx { names: &names }.plan_resolved(
            DiagKind::Check,
            Some("the trait bound `Cents: From<Dollars>` is not satisfied"),
            &notes,
            &resolved,
        );
        assert_eq!(plan.header.is_none(), kept, "{notes:?}");
        assert_eq!(plan.note.header_leaf, kept.then(into), "{notes:?}");
    }
}

// Property: a rustc header naming a bound that is not the recovered leaf is replaced, with the
//   consumer class sentence as the internal headline and the cause as the displayed one (the class
//   code is chosen by the anchor, not rustc's headline).
#[test]
fn promotes_a_mid_chain_symptom_bound_to_the_consumer_header() {
    // rustc opened the diagnostic on a getter bound (`LoginRequest: HasCredential<App>`) that is a
    // symptom, not the recovered root cause (a missing wiring). It is not a recovered leaf, so the
    // header should be replaced with the `CGP-E001` consumer form rather than kept as the symptom.
    let leaf = Leaf::MissingWiring(MissingWiring {
        component: "CredentialTypeProviderComponent".to_owned(),
        owner: "App".to_owned(),
        abstract_type: None,
        fix: MissingWiringFix::default(),
    });
    let resolved = cgp_resolved(
        "App",
        &["CanAuthenticate<LoginRequest>"],
        vec![one_path(
            leaf,
            vec![consumer("CanAuthenticate<LoginRequest>", "App")],
        )],
    );
    let plan = plan_resolved(
        DiagKind::Check,
        Some("the trait bound `LoginRequest: HasCredential<App>` is not satisfied"),
        &resolved,
        &empty_names(),
    );
    assert_eq!(
        plan.class_header.as_deref(),
        Some(
            "[CGP-E001] the consumer trait `CanAuthenticate<LoginRequest>` is not implemented for context `App`"
        )
    );
    // The displayed headline states the cause instead.
    assert_eq!(
        plan.header.as_deref(),
        Some("[CGP-E001] missing wiring for `CredentialTypeProviderComponent` on `App`")
    );
}

// Property: the class code follows the anchor's recorded class, never rustc's headline text, so an
//   `IsProviderFor` headline reads as the consumer, provider, or wrapper class its anchor chose
//   (the error-code catalog's `CGP-E002`).
#[test]
fn an_is_provider_for_headline_is_classed_by_its_anchor() {
    let resolved = cgp_resolved(
        "App",
        &["CanFoo"],
        vec![one_path(
            Leaf::Bound(Bound {
                summary: "App: DefaultNamespace".to_owned(),
                fix: None,
            }),
            vec![consumer("CanFoo", "App")],
        )],
    );
    // rustc's headline names a provider's `IsProviderFor`, but the anchor recovered a consumer, so
    // the class is the consumer's; the provider form the text rewrite gives rustc's headline is
    // kept as a second key for a declined re-report.
    let plan = plan_resolved(
        DiagKind::Check,
        Some("the trait bound `FooProvider: IsProviderFor<FooComponent, App>` is not satisfied"),
        &resolved,
        &ComponentNameMap::new(foo_names),
    );
    assert_eq!(
        plan.class_header.as_deref(),
        Some("[CGP-E001] the consumer trait `CanFoo` is not implemented for context `App`")
    );
    assert_eq!(
        plan.declined_header.as_deref(),
        Some(
            "[CGP-E002] the provider trait `Fooer` with context `App` is not implemented for provider `FooProvider`"
        )
    );
    assert_eq!(
        plan.header.as_deref(),
        Some("[CGP-E001] the trait bound `App: DefaultNamespace` is not satisfied")
    );
}

// Property: a `#[check_providers]` entry is the provider class, naming the provider in the class
//   sentence and stating the cause as the headline (the error-code catalog's `CGP-E002`).
#[test]
fn a_check_providers_entry_is_the_provider_class() {
    let mut resolved = cgp_resolved(
        "Rectangle",
        &["AreaCalculator"],
        vec![one_path(
            field_leaf("scale_factor", "Rectangle", FieldIssue::Missing),
            vec![provider(
                "AreaCalculator",
                "Rectangle",
                "ScaledArea<RectangleArea>",
            )],
        )],
    );
    resolved.class = ResolvedClass::Provider(ProviderFailure {
        provider: "ScaledArea<RectangleArea>".to_owned(),
    });
    let plan = plan_resolved(
        DiagKind::Check,
        Some("the trait bound `Rectangle: HasField<Symbol!(\"scale_factor\")>` is not satisfied"),
        &resolved,
        &empty_names(),
    );
    assert_eq!(
        plan.class_header.as_deref(),
        Some(
            "[CGP-E002] the provider trait `AreaCalculator` with context `Rectangle` is not \
             implemented for provider `ScaledArea<RectangleArea>`"
        )
    );
    assert_eq!(
        plan.header.as_deref(),
        Some("[CGP-E002] missing field `scale_factor` on `Rectangle`")
    );
}

// Property: an `IsProviderFor` bound whose subject is a `RedirectLookup`, with or without a leading
//   binder, reads as the consumer class, never as a provider named `RedirectLookup`.
#[test]
fn redirect_lookup_provider_follows_through_to_consumer_header() {
    let resolved = cgp_resolved(
        "App",
        &["CanFoo"],
        vec![one_path(
            Leaf::Bound(Bound {
                summary: "App: DefaultNamespace".to_owned(),
                fix: None,
            }),
            vec![consumer("CanFoo", "App")],
        )],
    );
    // An `IsProviderFor` bound whose subject is a `RedirectLookup` names only redirect plumbing,
    // the lookup resolved to no provider, so the header follows through to the consumer trait
    // rather than reporting `RedirectLookup<…>` as the provider. A leading `for<'a>` binder (a
    // higher-ranked obligation) is stripped before the check.
    for subject in [
        "RedirectLookup<App, Nil>",
        "for<'a> RedirectLookup<App, Nil>",
    ] {
        let plan = plan_resolved(
            DiagKind::Check,
            Some(&format!(
                "the trait bound `{subject}: IsProviderFor<FooComponent, App>` is not satisfied"
            )),
            &resolved,
            &ComponentNameMap::new(foo_names),
        );
        assert_eq!(
            plan.class_header.as_deref(),
            Some("[CGP-E001] the consumer trait `CanFoo` is not implemented for context `App`"),
            "subject `{subject}` should follow through the redirect to the consumer header",
        );
    }
}
