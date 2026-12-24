//! Tests for the rustc-free diagnosis model and its diagnostic plan.
//!
//! These exercise the wording and planning apart from the driver's emitter, so each case is a
//! plain unit test over a hand-built [`Resolved`], with no compiler in the loop. The dependency
//! chain each note carries is drawn from a dependency graph over structured node paths; the
//! graph's own rendering is pinned in the tests of `cargo-cgp-graph`, so here the focus is the note
//! assembly (lead, heading, indentation, singular vs plural) around it.

mod data;
mod groups;
mod headers;
mod headline;
mod helps;
mod notes;
mod plan;

use std::collections::{HashMap, HashSet};

use cargo_cgp_bounds::{AssocTypeMismatch, Bound};
use cargo_cgp_cause::{CanMergeCauses as _, DepNode, Subject};
use cargo_cgp_data::{
    DataTraitUnimplemented, FieldNotOptional, MissingVariant, PartialLacksDataTrait,
    VariantTypeMismatch,
};
use cargo_cgp_dispatch::{FieldlessVariant, PayloadWithoutTrait};
use cargo_cgp_error_processing::diagnosis::{assoc_mismatch_leaf, mismatch_leaf};
use cargo_cgp_error_processing::{
    CauseHeadline as _, CauseSignature as _, CoalescedHeadline as _, ConsumerHeader as _,
    DiagnosisPlan, MergedCause as _, PendingNote, PlanResolved as _, RenderNote as _,
};
use cargo_cgp_errors::SourceWithoutErrorKind;
use cargo_cgp_fields::{Field, FieldIssue, FieldTypeMismatch};
use cargo_cgp_graph::CanDrawGraph as _;
use cargo_cgp_leaf::{
    BuilderStepFailure, ConsumerFailure, DataOperationFailure, Leaf, ProviderFailure, Resolved,
    ResolvedClass, WrapperFailure,
};
use cargo_cgp_plan::DiagKind;
use cargo_cgp_providers::{
    NotAProvider, NotAProviderFix, ProviderForOtherArguments, WiringWithoutProviderFor,
};
use cargo_cgp_rewrite::{ComponentNameMap, ComponentTraitNames};
use cargo_cgp_wiring::{
    MissingDispatchEntry, MissingRedirectWiring, MissingRedirectWiringFix, MissingWiring,
    MissingWiringFix,
};

use super::support::{
    self, Cause, ChainNode, LeafCx, NamesCx, cause_notes, causes_of, dependency_tree_leaf,
    field_leaf, fix_help_messages, trait_hop,
};

/// The plan's `root cause:` note as text. The plan carries the note unrendered so the emitter can
/// elide it against what earlier diagnostics drew; a test has no such context, so it renders alone.
fn notes(plan: &DiagnosisPlan) -> Vec<String> {
    LeafCx.render_note(&plan.note, &mut HashSet::new())
}

/// The plan of a resolved failure, on the shipped wordings.
fn plan_resolved(
    kind: DiagKind,
    main_message: Option<&str>,
    resolved: &Resolved,
    names: &ComponentNameMap,
) -> DiagnosisPlan {
    NamesCx { names }.plan_resolved(kind, main_message, resolved)
}

/// The class headline of a resolved failure, on the shipped wordings.
fn consumer_header(resolved: &Resolved) -> String {
    LeafCx.consumer_header(resolved)
}

/// The signature of a resolved failure, on the shipped wordings.
fn cause_signature(resolved: &Resolved) -> String {
    LeafCx.cause_signature(resolved)
}

/// The one sentence that states every cause of `causes`, on the shipped wordings.
fn merged_cause(causes: &[Cause]) -> Option<String> {
    LeafCx.merged_cause(causes)
}

/// The headline of a block with `causes`, on the shipped wordings.
fn cause_headline(code: &str, class_sentence: &str, causes: &[Cause]) -> String {
    LeafCx.cause_headline(code, class_sentence, causes)
}

/// The headline of a block that coalesces `members`, on the shipped wordings.
fn coalesced_headline(members: &[&Resolved], causes: &[Cause]) -> String {
    LeafCx.coalesced_headline(members, causes)
}

/// Indent every line by the two spaces the note wording nests a dependency chain under its
/// `this is required through the dependency chain:` heading with.
fn indent2(chain: &str) -> String {
    chain
        .lines()
        .map(|line| format!("  {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A consumer-trait-impl hop node.
fn consumer(trait_ref: &str, context: &str) -> ChainNode {
    ChainNode::Hop(DepNode::Consumer {
        trait_ref: trait_ref.to_owned(),
        subject: Subject::Type(context.to_owned()),
        is_context: true,
    })
}

/// A provider-trait-impl hop node.
fn provider(trait_ref: &str, context: &str, provider: &str) -> ChainNode {
    ChainNode::Hop(DepNode::Provider {
        trait_ref: trait_ref.to_owned(),
        subject: Subject::Type(context.to_owned()),
        provider: provider.to_owned(),
    })
}

/// A redirect-lookup hop node (no dispatched key).
fn redirect(path: &str, table: &str) -> ChainNode {
    support::redirect(path, table, "")
}

/// The rendered dependency chain for a single path: the graph over just that path.
fn render_path(path: &[ChainNode]) -> String {
    LeafCx.render_graph(
        &LeafCx::graph_from_paths(&[path.to_vec()]),
        &mut HashSet::new(),
    )
}

/// A cause with one path down to `leaf` (the terminal node is `leaf` itself).
fn one_path(leaf: Leaf, hops: Vec<ChainNode>) -> Cause {
    let mut path = hops;
    path.push(ChainNode::Leaf(leaf.clone()));
    Cause {
        leaf,
        paths: vec![path],
    }
}

/// A `Resolved` for the common case: CGP consumer traits failing on the context itself, so both
/// the class is [`ResolvedClass::Consumer`] and `subject_is_context` is `true`. The wrapper-header
/// tests that vary those build `Resolved` explicitly instead.
fn cgp_resolved(context: &str, consumers: &[&str], causes: Vec<Cause>) -> Resolved {
    Resolved {
        context: context.to_owned(),
        consumers: consumers.iter().map(|c| (*c).to_owned()).collect(),
        class: ResolvedClass::Consumer(ConsumerFailure),
        subject_is_context: true,
        causes: causes_of(causes),
    }
}

/// An empty name map: the categorized-header paths worded from the resolution never consult it.
fn empty_names() -> ComponentNameMap {
    ComponentNameMap::new(HashMap::new)
}

/// A name map carrying one provider trait, for the `IsProviderFor` text-rewrite header path.
fn foo_names() -> HashMap<String, ComponentTraitNames> {
    let mut map = HashMap::new();
    map.insert(
        "FooComponent".to_owned(),
        ComponentTraitNames {
            consumer: "CanFoo".to_owned(),
            provider: "Fooer".to_owned(),
            params: 0,
        },
    );
    map
}

fn missing_field_leaf() -> Leaf {
    field_leaf("height", "Rectangle", FieldIssue::Missing)
}

fn missing_field_cause() -> Cause {
    one_path(
        missing_field_leaf(),
        vec![consumer("CanCalculateArea", "Rectangle")],
    )
}

/// One field-missing cause whose path shares a `getter` hop's prefix with its sibling: the branch
/// point of the merge test below.
fn field_cause(getter: &str, field: &str) -> Cause {
    one_path(
        field_leaf(field, "Person", FieldIssue::Missing),
        vec![
            consumer("CanGreet", "Person"),
            provider("Greeter", "Person", "GreetFullName"),
            trait_hop(getter, "Person"),
        ],
    )
}
