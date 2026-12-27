//! The displayed headline: one cause, causes merged by kind and owner, and mixed causes.

use super::*;

fn missing_field(name: &str, owner: &str, context: &str) -> Cause {
    one_path(
        field_leaf(name, owner, FieldIssue::Missing),
        vec![consumer("CanGreet", context)],
    )
}

fn missing_wiring(component: &str, owner: &str) -> Cause {
    one_path(
        Leaf::MissingWiring(MissingWiring {
            component: component.to_owned(),
            owner: owner.to_owned(),
            fix: MissingWiringFix::default(),
        }),
        vec![consumer("CanUseFoo", owner)],
    )
}

// Property: a resolved block with one cause takes that cause's sentence as its headline, after the
//   class code (the error-code catalog's `CGP-E001`).
#[test]
fn one_cause_is_the_headline() {
    let causes = vec![missing_field("height", "Rectangle", "Rectangle")];
    assert_eq!(
        merged_cause(&causes).as_deref(),
        Some("missing field `height` on `Rectangle`")
    );
    assert_eq!(
        cause_headline("CGP-E001", "unused", &causes),
        "[CGP-E001] missing field `height` on `Rectangle`"
    );
}

// Property: a merged statement names up to four causes, and a longer list names the first three and
//   counts the rest (the error-code catalog's `CGP-E001`).
#[test]
fn a_long_merged_headline_names_the_first_causes_and_counts_the_rest() {
    let fields = |names: &[&str]| -> Vec<Cause> {
        names
            .iter()
            .map(|name| missing_field(name, "App", "App"))
            .collect()
    };
    // One item past the cap is named in full, since its count would take as much room.
    assert_eq!(
        merged_cause(&fields(&["a", "b", "c", "d"])).as_deref(),
        Some("missing fields `a`, `b`, `c`, and `d` on `App`")
    );
    assert_eq!(
        merged_cause(&fields(&["a", "b", "c", "d", "e"])).as_deref(),
        Some("missing fields `a`, `b`, `c`, and 2 more on `App`")
    );
}

// Property: causes of one kind on one owner (fields of one struct, wiring of one context, entries
//   of one table) merge into one statement naming them all (the error-code catalog's `CGP-E001`).
#[test]
fn causes_of_one_kind_on_one_owner_merge() {
    let fields = vec![
        missing_field("first_name", "Person", "Person"),
        missing_field("last_name", "Person", "Person"),
    ];
    assert_eq!(
        merged_cause(&fields).as_deref(),
        Some("missing fields `first_name` and `last_name` on `Person`")
    );

    // A plain missing component and an unterminated redirect path are both missing wiring.
    let wiring = vec![
        missing_wiring("BarProviderComponent", "App"),
        one_path(
            Leaf::MissingRedirectWiring(MissingRedirectWiring {
                path: "@app.Baz".to_owned(),
                context: "App".to_owned(),
                fix: MissingRedirectWiringFix::default(),
            }),
            vec![consumer("CanUseFoo", "App")],
        ),
    ];
    assert_eq!(
        merged_cause(&wiring).as_deref(),
        Some("missing wiring for `BarProviderComponent` and `@app.Baz` on `App`")
    );

    let entries: Vec<Cause> = ["A", "B", "C"]
        .into_iter()
        .map(|key| {
            one_path(
                Leaf::MissingDispatchEntry(MissingDispatchEntry {
                    key: key.to_owned(),
                    table: "Sink".to_owned(),
                }),
                vec![consumer("CanHandle", "App")],
            )
        })
        .collect();
    assert_eq!(
        merged_cause(&entries).as_deref(),
        Some("missing entries for `A`, `B`, and `C` in provider `Sink`")
    );
}

// Property: causes of mixed kinds keep the class sentence with their count (the error-code
//   catalog's `CGP-E001`).
#[test]
fn mixed_causes_keep_the_class_sentence_with_a_count() {
    // One kind, but two owners: two fixes, so no single statement.
    let two_owners = vec![
        missing_field("name", "Inner", "Outer"),
        missing_field("name", "Outer", "Outer"),
    ];
    assert_eq!(merged_cause(&two_owners), None);
    let two_fields_of_two_owners = vec![
        missing_field("name", "Inner", "Outer"),
        missing_field("title", "Outer", "Outer"),
    ];
    assert_eq!(merged_cause(&two_fields_of_two_owners), None);
    // Two kinds on one owner.
    let two_kinds = vec![
        missing_field("name", "App", "App"),
        missing_wiring("BarProviderComponent", "App"),
    ];
    assert_eq!(merged_cause(&two_kinds), None);
    // A cause that is never stated together with another.
    let with_a_bound = vec![
        missing_field("name", "App", "App"),
        one_path(
            Leaf::Bound(Bound {
                summary: "f64: Eq".to_owned(),
                fix: None,
            }),
            vec![consumer("CanUseFoo", "App")],
        ),
    ];
    assert_eq!(merged_cause(&with_a_bound), None);

    let resolved = cgp_resolved("App", &["CanGreet"], two_kinds);
    let plan = plan_resolved(
        DiagKind::Check,
        Some("the trait bound `App: CanUseComponent<GreeterComponent>` is not satisfied"),
        &resolved,
        &empty_names(),
    );
    assert_eq!(
        plan.header.as_deref(),
        Some(
            "[CGP-E001] the consumer trait `CanGreet` is not implemented for context `App`: 2 root \
             causes"
        )
    );
}

// Property: a coalesced block whose causes are mixed names each member's class sentence, joined as
//   a list, with the cause count, and one with a single cause takes that cause as its headline
//   (`coalesced_headline`'s doc).
#[test]
fn a_coalesced_block_names_each_subject_when_its_causes_are_mixed() {
    let inner = cgp_resolved(
        "Inner",
        &["CanCompute"],
        vec![missing_field("name", "Inner", "Inner")],
    );
    let outer = cgp_resolved(
        "Outer",
        &["CanRun"],
        vec![
            missing_field("name", "Inner", "Outer"),
            missing_field("name", "Outer", "Outer"),
        ],
    );
    let causes: Vec<Cause> = outer.causes.to_vec();
    assert_eq!(
        coalesced_headline(&[&inner, &outer], &causes),
        "[CGP-E001] the consumer trait `CanCompute` is not implemented for context `Inner`, and \
         the consumer trait `CanRun` is not implemented for context `Outer`: 2 root causes"
    );
    // Sharing one cause, the same block states it alone.
    assert_eq!(
        coalesced_headline(&[&inner, &outer], &causes[..1]),
        "[CGP-E001] missing field `name` on `Inner`"
    );
    // Two providers checked on one context and failing for different causes are two subjects.
    let provider_check = |provider: &str, cause: Cause| Resolved {
        growing: None,
        class: ResolvedClass::Provider(ProviderFailure {
            provider: provider.to_owned(),
        }),
        ..cgp_resolved("App", &["Greeter"], vec![cause])
    };
    let hello = provider_check("GreetHello", missing_field("name", "App", "App"));
    let bye = provider_check("GreetBye", missing_wiring("FarewellComponent", "App"));
    let two_causes: Vec<Cause> = hello
        .causes
        .iter()
        .chain(bye.causes.iter())
        .cloned()
        .collect();
    let headline = coalesced_headline(&[&hello, &bye], &two_causes);
    assert!(
        headline.contains("`GreetHello`") && headline.contains("`GreetBye`"),
        "{headline}"
    );
    // A third subject joins the list before its last clause.
    let third = cgp_resolved(
        "Third",
        &["CanShow"],
        vec![missing_field("name", "Inner", "Third")],
    );
    assert_eq!(
        coalesced_headline(&[&inner, &outer, &third], &causes),
        "[CGP-E001] the consumer trait `CanCompute` is not implemented for context `Inner`, the \
         consumer trait `CanRun` is not implemented for context `Outer`, and the consumer trait \
         `CanShow` is not implemented for context `Third`: 2 root causes"
    );
}

// Property: the members of a coalesced block that fail on one subject share one clause of the class
//   sentence, which names each trait once, in the order the members arrive (`coalesced_headline`'s
//   and `distinct_subjects`' docs).
#[test]
fn members_with_one_subject_share_a_clause_that_names_each_trait_once() {
    let causes = vec![
        missing_field("name", "App", "App"),
        missing_wiring("BarProviderComponent", "App"),
    ];
    let first = cgp_resolved("App", &["CanFoo"], causes.clone());
    let second = cgp_resolved("App", &["CanFoo", "CanBar"], causes.clone());
    assert_eq!(
        coalesced_headline(&[&first, &second], &causes),
        "[CGP-E001] the consumer traits `CanFoo` and `CanBar` are not implemented for context \
         `App`: 2 root causes"
    );
}

/// A dispatched cause on `Shape`: the payload `name` without `trait_name`, or the fieldless variant
/// `name` when `fieldless` holds.
fn dispatched(name: &str, trait_name: &str, fieldless: bool) -> Cause {
    let leaf = if fieldless {
        Leaf::FieldlessVariant(FieldlessVariant {
            variant: name.to_owned(),
            trait_name: trait_name.to_owned(),
            owner: Some("Shape".to_owned()),
        })
    } else {
        Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
            payload: name.to_owned(),
            variant: name.to_owned(),
            trait_name: trait_name.to_owned(),
            owner: Some("Shape".to_owned()),
            fix: Default::default(),
        })
    };
    one_path(leaf, vec![consumer("HasArea", "Shape")])
}

// Property: dispatched payloads, or fieldless variants, that lack one trait are stated together,
//   while payloads that lack different traits, or a payload beside a fieldless variant, keep the
//   class sentence with their count (the design report's `mergeable` rule for `CGP-E130`; the
//   merged sentences are assumed from the change's own wording, which the design leaves open).
#[test]
fn dispatched_causes_merge_by_kind_and_trait() {
    let payloads = [
        dispatched("Square", "HasArea", false),
        dispatched("Triangle", "HasArea", false),
    ];
    assert_eq!(
        merged_cause(&payloads).as_deref(),
        Some("the payloads `Square` and `Triangle` do not implement `HasArea`")
    );
    let fieldless = [
        dispatched("Empty", "HasArea", true),
        dispatched("Unknown", "HasArea", true),
    ];
    assert_eq!(
        merged_cause(&fieldless).as_deref(),
        Some(
            "the fieldless variants `Empty` and `Unknown` have no payload that implements `HasArea`"
        )
    );
    let two_traits = [
        dispatched("Square", "HasArea", false),
        dispatched("Square", "HasName", false),
    ];
    assert_eq!(merged_cause(&two_traits), None);
    let mixed = [
        dispatched("Square", "HasArea", false),
        dispatched("Empty", "HasArea", true),
    ];
    assert_eq!(merged_cause(&mixed), None);
}

// Concern: two variants that hold one payload type are two causes that name one payload, so a
//   merged headline would read "the payloads `Square` and `Square`".
// Handled: merged_cause states no list that names an item twice, so the block keeps the class
//   sentence with its count.
#[test]
fn causes_that_name_one_payload_twice_keep_the_class_sentence() {
    let one_payload = |variant: &str| {
        one_path(
            Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
                payload: "Square".to_owned(),
                variant: variant.to_owned(),
                trait_name: "HasArea".to_owned(),
                owner: Some("Shape".to_owned()),
                fix: Default::default(),
            }),
            vec![consumer("HasArea", "Shape")],
        )
    };
    let causes = [one_payload("Small"), one_payload("Large")];
    assert_eq!(merged_cause(&causes), None);
    assert_eq!(
        cause_headline(
            "CGP-E003",
            "the trait `HasArea` is not implemented for `Shape`",
            &causes
        ),
        "[CGP-E003] the trait `HasArea` is not implemented for `Shape`: 2 root causes"
    );
}
