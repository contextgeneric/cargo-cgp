//! The `root cause:` note: merging causes, stacking chains, eliding shared tails, and the leaf
//! codes and signatures the note is built from.

use super::*;

// Property: every root-cause leaf carries its own tree code, an ordinary bound keeps the compiler's
//   phrasing, and the `root cause:` lead repeats its leaf's code (the error-code catalog's tree
//   codes).
#[test]
fn dependency_tree_leaf_codes_every_root_cause() {
    // Each root-cause leaf carries its own `CGP-E1xx` code as a tree entry.
    assert_eq!(
        dependency_tree_leaf(&field_leaf("name", "App", FieldIssue::Missing)),
        "[CGP-E110] missing field `name` on `App`"
    );
    assert_eq!(
        dependency_tree_leaf(&Leaf::MissingWiring(MissingWiring {
            component: "BarProviderComponent".to_owned(),
            owner: "App".to_owned(),
            similar: NearMiss::default(),
            routing: RoutingFix::default(),
        })),
        "[CGP-E113] missing wiring for `BarProviderComponent` on `App`"
    );
    assert_eq!(
        dependency_tree_leaf(&field_leaf("name", "Person", FieldIssue::Present)),
        "[CGP-E111] `HasField` not derived for field `name` of `Person`"
    );
    assert_eq!(
        dependency_tree_leaf(&Leaf::FieldTypeMismatch(FieldTypeMismatch {
            name: "height".to_owned(),
            owner: "Rectangle".to_owned(),
            expected: "f64".to_owned(),
            expected_normalized: None,
            actual: "i32".to_owned(),
        })),
        "[CGP-E112] field `height` on `Rectangle` has type `i32`, but `f64` is required"
    );
    assert_eq!(
        dependency_tree_leaf(&Leaf::MissingDispatchEntry(MissingDispatchEntry {
            key: "Tagged<Bytes>".to_owned(),
            table: "SinkHandlers".to_owned(),
        })),
        "[CGP-E114] missing entry for `Tagged<Bytes>` in provider `SinkHandlers`"
    );
    assert_eq!(
        dependency_tree_leaf(&Leaf::NotAProvider(NotAProvider {
            provider: "QueryBalanceRequest".to_owned(),
            adapter: AdapterFix::default(),
            provides: ProvidesFix::default(),
            core: CoreProviderFix::default(),
            provider_trait: "ApiHandler".to_owned(),
        })),
        "[CGP-E115] `QueryBalanceRequest` is not a provider of `ApiHandler`"
    );
    assert_eq!(
        dependency_tree_leaf(&Leaf::AssocTypeMismatch(AssocTypeMismatch {
            assoc: "Error".to_owned(),
            trait_name: "HasErrorType".to_owned(),
            owner: "App".to_owned(),
            expected: "AppError".to_owned(),
            expected_normalized: None,
            actual: "String".to_owned(),
            component: Some("ErrorTypeProviderComponent".to_owned()),
            dispatch: cargo_cgp_error_processing::DispatchMismatchFix::default(),
        })),
        "[CGP-E116] abstract type `Error` of `HasErrorType` on `App` is `String`, but `AppError` is required"
    );
    // An ordinary bound keeps the compiler's phrasing, under its own code.
    assert_eq!(
        dependency_tree_leaf(&Leaf::Bound(Bound {
            summary: "f64: Eq".to_owned(),
            fix: cargo_cgp_error_processing::BoundFix::default(),
        })),
        "[CGP-E117] the trait bound `f64: Eq` is not satisfied"
    );

    // The `root cause:` lead carries the same code as the leaf it names.
    assert_eq!(
        dependency_leaf_code(&field_leaf("name", "App", FieldIssue::Missing)),
        "CGP-E110"
    );
    assert_eq!(
        dependency_leaf_code(&Leaf::Bound(Bound {
            summary: "f64: Eq".to_owned(),
            fix: cargo_cgp_error_processing::BoundFix::default(),
        })),
        "CGP-E117"
    );
}

// Property: a provider for other arguments names the context as its `for`, or the parameter a
//   component argument binds, with several impls as alternatives (the error-code catalog's
//   `CGP-E127`).
#[test]
fn a_provider_for_other_arguments_names_the_argument_it_takes() {
    // The context reads as the `for` of a `#[cgp_impl]` header.
    assert_eq!(
        dependency_tree_leaf(&Leaf::ProviderForOtherArguments(
            ProviderForOtherArguments {
                provider: "GreetPerson".to_owned(),
                provider_trait: "Greeter".to_owned(),
                param: None,
                provided: vec!["Person".to_owned()],
                required: "Robot".to_owned(),
            }
        )),
        "[CGP-E127] `GreetPerson` implements `Greeter` only for `Person`, not `Robot`"
    );
    // A component argument reads as the parameter it binds, and several impls as alternatives.
    assert_eq!(
        dependency_tree_leaf(&Leaf::ProviderForOtherArguments(
            ProviderForOtherArguments {
                provider: "ComputeArea".to_owned(),
                provider_trait: "Computer".to_owned(),
                param: Some("Input".to_owned()),
                provided: vec!["Circle".to_owned(), "Rectangle".to_owned()],
                required: "Square".to_owned(),
            }
        )),
        "[CGP-E127] `ComputeArea` implements `Computer` only with `Input = Circle` or `Input = Rectangle`, not `Input = Square`"
    );
}

// Property: for all failures, `cause_signature` is equal exactly when the context, the consumer
//   traits, and each cause's lead are, whatever the dependency paths (its doc).
#[test]
fn cause_signature_matches_re_reports_and_separates_distinct_failures() {
    let missing_name = || {
        one_path(
            field_leaf("name", "App", FieldIssue::Missing),
            vec![consumer("CanGreet", "App")],
        )
    };
    // Same context, consumer, and cause reached at two sites (a re-report) shares a signature,
    // even though the dependency paths differ (the path is not part of the signature).
    let at_check = cgp_resolved("App", &["CanGreet"], vec![missing_name()]);
    let at_call = cgp_resolved(
        "App",
        &["CanGreet"],
        vec![one_path(
            field_leaf("name", "App", FieldIssue::Missing),
            vec![consumer("CanGreet", "App"), trait_hop("Different", "App")],
        )],
    );
    assert_eq!(cause_signature(&at_check), cause_signature(&at_call));

    // A different consumer is a distinct failure, never merged, so no trait is hidden.
    let other_consumer = cgp_resolved("App", &["CanShout"], vec![missing_name()]);
    assert_ne!(cause_signature(&at_check), cause_signature(&other_consumer));

    // A different cause is a distinct fix, never merged.
    let other_cause = cgp_resolved(
        "App",
        &["CanGreet"],
        vec![one_path(
            field_leaf("age", "App", FieldIssue::Missing),
            vec![consumer("CanGreet", "App")],
        )],
    );
    assert_ne!(cause_signature(&at_check), cause_signature(&other_cause));
}

// Property: `quoted_list` joins names with the Oxford comma, and a mismatch's required type shows
//   both its projection and its reduction when they differ (the error-code catalog's `CGP-E004`).
#[test]
fn wording_helpers_format_directly() {
    assert_eq!(quoted_list(&[]), "");
    assert_eq!(quoted_list(&["a".to_owned()]), "`a`");
    assert_eq!(
        quoted_list(&["a".to_owned(), "b".to_owned()]),
        "`a` and `b`"
    );
    assert_eq!(
        quoted_list(&["a".to_owned(), "b".to_owned(), "c".to_owned()]),
        "`a`, `b`, and `c`"
    );

    // A required type that projects through the context's own wiring carries both forms: the
    // projection says where the requirement comes from, the reduction says what it resolves to.
    assert_eq!(
        dependency_tree_leaf(&Leaf::FieldTypeMismatch(FieldTypeMismatch {
            name: "database".to_owned(),
            owner: "App".to_owned(),
            expected: "Pool<<App as HasDbType>::Db>".to_owned(),
            expected_normalized: Some("Pool<Postgres>".to_owned()),
            actual: "Pool<Sqlite>".to_owned(),
        })),
        "[CGP-E112] field `database` on `App` has type `Pool<Sqlite>`, but \
         `Pool<<App as HasDbType>::Db>` (`Pool<Postgres>`) is required"
    );

    let cause = missing_field_cause();
    assert!(
        cause_notes(std::slice::from_ref(&cause), None)[0]
            .starts_with("root cause: [CGP-E110] missing field `height` on `Rectangle`")
    );
    assert_eq!(
        fix_help_messages(std::slice::from_ref(&cause)),
        vec!["add the field `height` to `Rectangle`".to_owned()]
    );
}

/// Two causes sharing a dependency prefix collapse into a single `root causes:` note: the shared
/// prefix appears once, each cause is listed up front, and the merged graph branches to the two
/// distinct leaves. A lone cause keeps its own `root cause:` note.
// Property: causes sharing a dependency prefix render as one `root causes:` note listing each
//   cause, with the prefix once, and a lone cause keeps the singular `root cause:` form.
#[test]
fn merges_two_causes_sharing_a_root_into_one_note() {
    let causes = vec![
        field_cause("HasFirstName", "first_name"),
        field_cause("HasLastName", "last_name"),
    ];

    let notes = cause_notes(&causes, None);
    assert_eq!(notes.len(), 1, "the two causes merge into one note");
    assert_eq!(
        notes[0],
        "root causes:\n\
         \x20 - [CGP-E110] missing field `first_name` on `Person`\n\
         \x20 - [CGP-E110] missing field `last_name` on `Person`\n\
         this is required through the dependency chain:\n\
         \x20 [CGP-E101] consumer trait impl `CanGreet` for context `Person`\n\
         \x20 └─ [CGP-E102] provider trait impl `Greeter` with context `Person` for provider `GreetFullName`\n\
         \x20   ├─ [CGP-E104] trait impl `HasFirstName` for `Person`\n\
         \x20   │ └─ [CGP-E110] missing field `first_name` on `Person`\n\
         \x20   └─ [CGP-E104] trait impl `HasLastName` for `Person`\n\
         \x20     └─ [CGP-E110] missing field `last_name` on `Person`"
    );

    // A single cause is not merged, so it keeps the `root cause:` (singular) form.
    let single = cause_notes(std::slice::from_ref(&causes[0]), None);
    assert_eq!(single.len(), 1);
    assert!(single[0].starts_with("root cause: [CGP-E110] missing field `first_name`"));
}

/// Two causes reached through *independent* consumer chains that share no node still collapse into
/// one note (the `parallel_consumers` shape), not two: the `root causes:` heading lists each
/// distinct leaf, and the graph renders the root chains as the branches of one root branch.
/// Grouping by root cause renders them as one note; a merge that grouped by shared prefix alone
/// would emit two notes here.
// Property: causes reached through independent chains render as one note listing each leaf, with
//   the root chains as the branches of one root branch.
#[test]
fn independent_root_causes_render_as_one_note_with_branched_chains() {
    let causes = vec![
        one_path(
            field_leaf("height", "App", FieldIssue::Missing),
            vec![consumer("CanCalculateArea", "App")],
        ),
        one_path(
            field_leaf("width", "App", FieldIssue::Missing),
            vec![consumer("CanReportWidth", "App")],
        ),
    ];

    let notes = cause_notes(&causes, None);
    assert_eq!(
        notes.len(),
        1,
        "independent causes still merge into one note"
    );
    assert_eq!(
        notes[0],
        "root causes:\n\
         \x20 - [CGP-E110] missing field `height` on `App`\n\
         \x20 - [CGP-E110] missing field `width` on `App`\n\
         this is required through the dependency chain:\n\
         \x20 ├─ [CGP-E101] consumer trait impl `CanCalculateArea` for context `App`\n\
         \x20 │ └─ [CGP-E110] missing field `height` on `App`\n\
         \x20 └─ [CGP-E101] consumer trait impl `CanReportWidth` for context `App`\n\
         \x20   └─ [CGP-E110] missing field `width` on `App`"
    );
}

/// A block whose every root an earlier block already drew still renders its own chain.
///
/// The cross-block elision exists to trim a long shared *tail* hanging under a block's own distinct
/// prefix. A block with no distinct prefix at all is the degenerate case rather than the case it
/// was built for: eliding there removes the whole derivation and leaves the block asserting a cause
/// with no account of where it came from. Such a block has already survived de-duplication, so it
/// is a distinct failure that merely runs through ground another one covered, and it earns its
/// chain.
// Property: a block whose every root an earlier block drew still renders its own chain
//   (`DependencyGraph::fully_elided_by`'s doc).
#[test]
fn a_wholly_contained_block_still_renders_its_chain() {
    let leaf = missing_field_leaf();
    // A wrapper block whose chain runs *through* the consumer's own chain.
    let wrapper = Cause {
        leaf: leaf.clone(),
        paths: vec![vec![
            trait_hop("CanCalculateAreaChecked", "Rectangle"),
            consumer("CanCalculateArea", "Rectangle"),
            ChainNode::Leaf(leaf.clone()),
        ]],
    };
    // The consumer block: a strict suffix of it, so every one of its roots was already drawn.
    let inner = one_path(
        leaf.clone(),
        vec![consumer("CanCalculateArea", "Rectangle")],
    );

    let mut seen = std::collections::HashSet::new();
    let first = PendingNote {
        causes: [wrapper].into_iter().collect(),
        header_leaf: None,
    }
    .render(&mut seen);
    let second = PendingNote {
        causes: [inner].into_iter().collect(),
        header_leaf: None,
    }
    .render(&mut seen);

    assert!(first[0].contains("this is required through the dependency chain:"));
    assert!(
        second[0].contains("this is required through the dependency chain:"),
        "the contained block keeps a chain rather than degenerating to a bare lead"
    );
    assert!(
        second[0].contains("consumer trait impl `CanCalculateArea` for context `Rectangle`"),
        "and renders its nodes in full"
    );
    assert!(
        !second[0].contains("(*)"),
        "rendered against a fresh set, so nothing points at another block"
    );
}

/// The partial case is untouched: a block with its own prefix still elides the shared tail, keeping
/// the `(*)` marker and the leaves beneath it.
// Property: a block with its own prefix elides the tail an earlier block drew, keeping the `(*)`
//   marker and the leaves beneath it (`DependencyGraph::render_seen`'s doc).
#[test]
fn a_partly_contained_block_still_elides_its_shared_tail() {
    let leaf = missing_field_leaf();
    let inner = one_path(
        leaf.clone(),
        vec![consumer("CanCalculateArea", "Rectangle")],
    );
    let outer = Cause {
        leaf: leaf.clone(),
        paths: vec![vec![
            trait_hop("CanCalculateAreaChecked", "Rectangle"),
            consumer("CanCalculateArea", "Rectangle"),
            ChainNode::Leaf(leaf.clone()),
        ]],
    };

    let mut seen = std::collections::HashSet::new();
    let _first = PendingNote {
        causes: [inner].into_iter().collect(),
        header_leaf: None,
    }
    .render(&mut seen);
    let second = PendingNote {
        causes: [outer].into_iter().collect(),
        header_leaf: None,
    }
    .render(&mut seen);

    assert!(
        second[0].contains("(*)"),
        "the shared tail is still elided under the block's own prefix"
    );
    assert!(
        second[0].contains("missing field `height` on `Rectangle`"),
        "and the elided branch still bottoms out at the root cause"
    );
}

// Property: below a dispatch step to a fieldless variant, a hop writes each empty list as the
//   `Nil` payload in its trait, its subject, and a redirect's key, and a dispatch hop is left as it
//   is (the postcondition of `DepNode::write_empty_lists_as_nil`).
#[test]
fn hops_below_a_fieldless_variant_write_empty_lists_as_nil() {
    let mut provider = DepNode::Provider {
        trait_ref: "Encoder<Product![]>".to_owned(),
        subject: Subject::Type("App".to_owned()),
        provider: "UseContext".to_owned(),
    };
    provider.write_empty_lists_as_nil();
    assert_eq!(
        provider.render(),
        "[CGP-E102] provider trait impl `Encoder<Nil>` with context `App` for provider `UseContext`"
    );
    let mut trait_hop = DepNode::Trait {
        trait_ref: "HasArea".to_owned(),
        subject: Subject::Type("Product![]".to_owned()),
    };
    trait_hop.write_empty_lists_as_nil();
    assert_eq!(
        trait_hop.render(),
        "[CGP-E104] trait impl `HasArea` for `Nil`"
    );
    let mut consumer = DepNode::Consumer {
        trait_ref: "CanEncode<Product![]>".to_owned(),
        subject: Subject::Type("App".to_owned()),
        is_context: true,
    };
    consumer.write_empty_lists_as_nil();
    assert_eq!(
        consumer.render(),
        "[CGP-E101] consumer trait impl `CanEncode<Nil>` for context `App`"
    );
    let mut redirect = DepNode::Redirect {
        path: "@EncoderComponent".to_owned(),
        table: "App".to_owned(),
        key: "Product![]".to_owned(),
    };
    redirect.write_empty_lists_as_nil();
    assert_eq!(
        redirect,
        DepNode::Redirect {
            path: "@EncoderComponent".to_owned(),
            table: "App".to_owned(),
            key: "Nil".to_owned(),
        },
        "the redirect's key, part of its identity, names the payload"
    );
    let mut dispatch = DepNode::Dispatch {
        method: "encode".to_owned(),
        variant: "Empty".to_owned(),
    };
    dispatch.write_empty_lists_as_nil();
    assert_eq!(
        dispatch.render(),
        "[CGP-E105] the dispatch of `encode` to the variant `Empty`"
    );
}
