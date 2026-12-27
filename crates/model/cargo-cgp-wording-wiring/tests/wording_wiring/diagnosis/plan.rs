//! Planning a resolved failure: the header, lead, and note a check or use-site failure becomes.

use super::*;

// Property: a check failing on a missing field plans the cause as headline, the class sentence as
//   the internal headline, the note, and the add-field `help` (the error-code catalog's `CGP-E001`
//   and `CGP-E110`).
#[test]
fn plans_a_missing_field_check_failure() {
    let cause = missing_field_cause();
    let path = cause.paths[0].clone();
    let resolved = cgp_resolved("Rectangle", &["CanCalculateArea"], vec![cause]);
    let plan = plan_resolved(
        DiagKind::Check,
        Some(
            "the trait bound `Rectangle: CanUseComponent<AreaCalculatorComponent>` is not satisfied",
        ),
        &resolved,
        &empty_names(),
    );

    // The headline states the cause; the class sentence stays as the internal headline.
    assert_eq!(
        plan.header.as_deref(),
        Some("[CGP-E001] missing field `height` on `Rectangle`")
    );
    assert_eq!(
        plan.class_header.as_deref(),
        Some(
            "[CGP-E001] the consumer trait `CanCalculateArea` is not implemented for context `Rectangle`"
        )
    );
    assert!(plan.coalesces());
    assert_eq!(
        plan.helps,
        vec!["add the field `height` to `Rectangle`".to_owned()]
    );
    assert_eq!(
        notes(&plan),
        vec![format!(
            "root cause: [CGP-E110] missing field `height` on `Rectangle`\n\
             this is required through the dependency chain:\n{}",
            indent2(&render_path(&path))
        )]
    );
}

// Property: a check failing on missing wiring plans the cause as headline, the note, and the wiring
//   `help` (the error-code catalog's `CGP-E113`).
#[test]
fn plans_a_missing_wiring_check_failure() {
    let leaf = Leaf::MissingWiring(MissingWiring {
        component: "BarProviderComponent".to_owned(),
        owner: "App".to_owned(),
        fix: MissingWiringFix::default(),
    });
    let cause = one_path(leaf, vec![consumer("CanUseFoo", "App")]);
    let path = cause.paths[0].clone();
    let resolved = cgp_resolved("App", &["CanUseFoo"], vec![cause]);
    let plan = plan_resolved(
        DiagKind::Check,
        Some("the trait bound `App: CanUseComponent<FooProviderComponent>` is not satisfied"),
        &resolved,
        &empty_names(),
    );

    assert_eq!(
        plan.header.as_deref(),
        Some("[CGP-E001] missing wiring for `BarProviderComponent` on `App`")
    );
    assert_eq!(
        plan.helps,
        vec!["wire `BarProviderComponent` to a provider in the wiring of `App`".to_owned()]
    );
    assert_eq!(
        notes(&plan),
        vec![format!(
            "root cause: [CGP-E113] missing wiring for `BarProviderComponent` on `App`\n\
             this is required through the dependency chain:\n{}",
            indent2(&render_path(&path))
        )]
    );
}

// Property: a check failing on a missing table entry plans the cause as headline, the note, and the
//   entry `help` (the error-code catalog's `CGP-E114`).
#[test]
fn plans_a_missing_dispatch_entry_check_failure() {
    let leaf = Leaf::MissingDispatchEntry(MissingDispatchEntry {
        key: "Tagged<Bytes>".to_owned(),
        table: "SinkHandlers".to_owned(),
    });
    let cause = one_path(leaf, vec![consumer("CanHandle<Prog, _>", "App")]);
    let path = cause.paths[0].clone();
    let resolved = cgp_resolved("App", &["CanHandle<Prog, _>"], vec![cause]);
    let plan = plan_resolved(
        DiagKind::MethodNotFound,
        Some("the trait bound `App: CanHandle<Sink, Tagged<Bytes>>` is not satisfied"),
        &resolved,
        &empty_names(),
    );

    assert_eq!(
        plan.helps,
        vec!["add an entry for `Tagged<Bytes>` to `SinkHandlers`".to_owned()]
    );
    assert_eq!(
        notes(&plan),
        vec![format!(
            "root cause: [CGP-E114] missing entry for `Tagged<Bytes>` in provider `SinkHandlers`\n\
             this is required through the dependency chain:\n{}",
            indent2(&render_path(&path))
        )]
    );
}

// Property: a check failing on a type that is not a provider plans its `root cause:` note, and no
//   `help` when no adapter, other component, or core provider is confirmed (the error-code
//   catalog's `CGP-E115`).
#[test]
fn plans_a_not_a_provider_check_failure() {
    let leaf = Leaf::NotAProvider(NotAProvider {
        provider: "QueryBalanceRequest".to_owned(),
        provider_trait: "ApiHandler".to_owned(),
        fix: NotAProviderFix::default(),
    });
    let cause = one_path(
        leaf,
        vec![consumer("CanHandleApi<QueryBalanceApi>", "MockApp")],
    );
    let path = cause.paths[0].clone();
    let resolved = cgp_resolved("MockApp", &["CanHandleApi<QueryBalanceApi>"], vec![cause]);
    let plan = plan_resolved(DiagKind::Check, None, &resolved, &empty_names());

    assert!(plan.helps.is_empty());
    assert_eq!(
        notes(&plan),
        vec![format!(
            "root cause: [CGP-E115] `QueryBalanceRequest` is not a provider of `ApiHandler`\n\
             this is required through the dependency chain:\n{}",
            indent2(&render_path(&path))
        )]
    );
}

// Property: a check failing on a missing path plans the path as the wiring cause and its `help`
//   writes the path as a key (the error-code catalog's `CGP-E113`).
#[test]
fn plans_a_missing_redirect_wiring_check_failure() {
    let leaf = Leaf::MissingRedirectWiring(MissingRedirectWiring {
        path: "@app.finance.types.QuantityTypeProviderComponent".to_owned(),
        context: "App".to_owned(),
        fix: MissingRedirectWiringFix::default(),
    });
    let cause = one_path(
        leaf,
        vec![
            consumer("HasQuantityType", "App"),
            redirect("@app.finance.types.QuantityTypeProviderComponent", "App"),
        ],
    );
    let path = cause.paths[0].clone();
    let resolved = cgp_resolved("App", &["HasQuantityType"], vec![cause]);
    let plan = plan_resolved(DiagKind::Check, None, &resolved, &empty_names());

    assert_eq!(
        plan.helps,
        vec![
            "wire `@app.finance.types.QuantityTypeProviderComponent` to a provider in the wiring \
             of `App`"
                .to_owned()
        ]
    );
    assert_eq!(
        notes(&plan),
        vec![format!(
            "root cause: [CGP-E113] missing wiring for \
             `@app.finance.types.QuantityTypeProviderComponent` on `App`\n\
             this is required through the dependency chain:\n{}",
            indent2(&render_path(&path))
        )]
    );
}

// Property: a field type mismatch takes the `CGP-E004` header, which states the leaf, so the note
//   carries the chain alone (the error-code catalog's `CGP-E004`).
#[test]
fn plans_a_field_type_mismatch() {
    let leaf = Leaf::FieldTypeMismatch(FieldTypeMismatch {
        name: "height".to_owned(),
        owner: "Rectangle".to_owned(),
        expected: "f64".to_owned(),
        expected_normalized: None,
        actual: "i32".to_owned(),
    });
    let cause = one_path(
        leaf.clone(),
        vec![consumer("CanCalculateArea", "Rectangle")],
    );
    let path = cause.paths[0].clone();
    let resolved = cgp_resolved("Rectangle", &["CanCalculateArea"], vec![cause]);
    let plan = plan_resolved(
        DiagKind::TypeMismatch,
        Some(
            "type mismatch resolving `<Rectangle as HasField<Symbol!(\"height\")>>::Value == f64`",
        ),
        &resolved,
        &empty_names(),
    );

    assert_eq!(
        plan.header.as_deref(),
        Some("[CGP-E004] field `height` on `Rectangle` has type `i32`, but `f64` is required")
    );
    assert!(plan.helps.is_empty());
    // The `[CGP-E004]` header states the leaf, so the note carries the chain alone.
    assert_eq!(
        notes(&plan),
        vec![format!(
            "this is required through the dependency chain:\n{}",
            indent2(&render_path(&path))
        )]
    );
    assert_eq!(mismatch_leaf(&resolved), Some(&leaf));
}

/// An abstract-type mismatch is the `HasField` mismatch's sibling: the same `E0271` projection
/// failure on a CGP abstract type instead of a field value, so it takes the `[CGP-E005]` header and
/// carries the wiring fix in a `help`.
// Property: an abstract-type mismatch takes the `CGP-E005` header and carries the `UseType` wiring
//   `help` (the error-code catalog's `CGP-E005`).
#[test]
fn plans_an_abstract_type_mismatch() {
    let leaf = Leaf::AssocTypeMismatch(AssocTypeMismatch {
        assoc: "Error".to_owned(),
        trait_name: "HasErrorType".to_owned(),
        owner: "App".to_owned(),
        expected: "AppError".to_owned(),
        expected_normalized: None,
        actual: "String".to_owned(),
        component: Some("ErrorTypeProviderComponent".to_owned()),
        dispatch: None,
    });
    let cause = one_path(leaf.clone(), vec![consumer("CanRaiseHttpError", "App")]);
    let path = cause.paths[0].clone();
    let resolved = cgp_resolved("App", &["CanRaiseHttpError"], vec![cause]);
    let plan = plan_resolved(
        DiagKind::TypeMismatch,
        Some("type mismatch resolving `<App as HasErrorType>::Error == AppError`"),
        &resolved,
        &empty_names(),
    );

    assert_eq!(
        plan.header.as_deref(),
        Some(
            "[CGP-E005] abstract type `Error` of `HasErrorType` on `App` is `String`, but `AppError` is required"
        )
    );
    assert_eq!(
        plan.helps,
        vec![
            "wire `ErrorTypeProviderComponent` to `UseType<AppError>` in the wiring for `App`, or change the provider to work with `String`"
        ]
    );
    // The `[CGP-E005]` header states the leaf, so the note carries the chain alone.
    assert_eq!(
        notes(&plan),
        vec![format!(
            "this is required through the dependency chain:\n{}",
            indent2(&render_path(&path))
        )]
    );
    assert_eq!(assoc_mismatch_leaf(&resolved), Some(&leaf));
}

/// An associated type on a trait that is *not* a CGP abstract-type component reads as an
/// `associated type` and carries no `help`: there is no wiring entry to name, since the type is
/// fixed by whatever impl supplies it.
// Property: a mismatch on an associated type that is no CGP abstract type reads `associated type`
//   and carries no `help` (the error-code catalog's `CGP-E005`).
#[test]
fn plans_a_plain_associated_type_mismatch() {
    let leaf = Leaf::AssocTypeMismatch(AssocTypeMismatch {
        assoc: "Item".to_owned(),
        trait_name: "Iterator".to_owned(),
        owner: "Feed".to_owned(),
        expected: "u8".to_owned(),
        expected_normalized: None,
        actual: "u16".to_owned(),
        component: None,
        dispatch: None,
    });
    let resolved = cgp_resolved(
        "App",
        &["CanRead"],
        vec![one_path(leaf, vec![consumer("CanRead", "App")])],
    );
    let plan = plan_resolved(
        DiagKind::TypeMismatch,
        Some("type mismatch resolving `<Feed as Iterator>::Item == u8`"),
        &resolved,
        &empty_names(),
    );

    assert_eq!(
        plan.header.as_deref(),
        Some(
            "[CGP-E005] associated type `Item` of `Iterator` on `Feed` is `u16`, but `u8` is required"
        )
    );
    assert!(plan.helps.is_empty());
}

// Property: a consumer-method `E0599`, whose rustc header names no wiring trait, is still worded
//   from the resolution (the error-code catalog's `CGP-E001`).
#[test]
fn plans_a_use_site_method_failure() {
    let leaf = field_leaf("name", "Person", FieldIssue::Missing);
    let resolved = cgp_resolved(
        "Person",
        &["CanGreet"],
        vec![one_path(leaf, vec![consumer("CanGreet", "Person")])],
    );
    // A consumer-method `E0599` names no wiring trait, yet the header is still worded from the
    // resolution.
    let plan = plan_resolved(
        DiagKind::MethodNotFound,
        Some("method `greet` not found for this struct"),
        &resolved,
        &empty_names(),
    );
    assert_eq!(
        plan.header.as_deref(),
        Some("[CGP-E001] missing field `name` on `Person`")
    );
}

// Concern: a block that lists causes beside a lookup that grows would read as complete, and the
//   reader would meet the growth only once the causes are fixed.
// Handled: one more note says so.
// Property: the note is there exactly when a lookup grows, after the note on the causes. The
//   headlines, the helps, and the note on the causes do not depend on it.
#[test]
fn a_lookup_that_grows_adds_one_note_alone() {
    let plan_with = |growing: Option<&str>| {
        let resolved = Resolved {
            growing: growing.map(str::to_owned),
            ..cgp_resolved(
                "Rectangle",
                &["CanCalculateArea"],
                vec![missing_field_cause()],
            )
        };
        let message = "the trait bound `Rectangle: CanUseComponent<AreaCalculatorComponent>` is not satisfied";
        plan_resolved(DiagKind::Check, Some(message), &resolved, &empty_names())
    };
    let (alone, beside) = (
        plan_with(None),
        plan_with(Some("CanCalculateArea<Vec<u8>>")),
    );
    let note = "the lookup also grows at every step (`CanCalculateArea<Vec<u8>>`, …)".to_owned();
    assert_eq!(notes(&alone).len(), 1);
    assert_eq!(notes(&beside), [notes(&alone), vec![note]].concat());
    assert_eq!(beside.header, alone.header);
    assert_eq!(beside.class_header, alone.class_header);
    assert_eq!(beside.declined_header, alone.declined_header);
    assert_eq!(beside.helps, alone.helps);
}
