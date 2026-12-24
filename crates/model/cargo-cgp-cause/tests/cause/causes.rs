//! The [`Causes`](cargo_cgp_cause::Causes) set and the *one cause per distinct leaf* invariant it
//! enforces by construction, over a leaf of the tests' own. The merge needs no more of a leaf than
//! its context wires.

use cargo_cgp_cause::{
    CanMergeCauses as _, CauseReconciler, CauseReconcilerComponent, ChainNode, DepNode, FixClearer,
    FixClearerComponent, HasLeafType, LeafTypeProviderComponent, Subject,
    UnimplementedProviderRecognizer, UnimplementedProviderRecognizerComponent,
};
use cgp::prelude::*;

/// A root cause with one `help` fact, which is not part of its identity.
#[derive(Debug, Clone, PartialEq)]
struct SmallLeaf {
    name: &'static str,
    hint: Option<&'static str>,
}

/// Clears the hint.
#[cgp_impl(new ClearHint)]
impl FixClearer<SmallLeaf> {
    fn clear_fix(&self, cause: &mut SmallLeaf) {
        cause.hint = None;
    }
}

/// Keeps the hint on which both routes agree.
#[cgp_impl(new ReconcileHint)]
#[use_type(HasLeafType.{Leaf = SmallLeaf})]
impl CauseReconciler<SmallLeaf> {
    fn reconcile_cause(&self, cause: &mut SmallLeaf, other: SmallLeaf) {
        if cause.hint != other.hint {
            cause.hint = None;
        }
    }
}

/// Recognizes the cause that is named as its provider.
#[cgp_impl(new RecognizeByName)]
impl UnimplementedProviderRecognizer<SmallLeaf> {
    fn is_unimplemented_provider(&self, cause: &SmallLeaf, provider: &str) -> bool {
        cause.name == provider
    }
}

/// A context that merges causes, and words none.
struct MergeCx;

delegate_components! {
    MergeCx {
        LeafTypeProviderComponent: UseType<SmallLeaf>,
        FixClearerComponent: ClearHint,
        CauseReconcilerComponent: ReconcileHint,
        UnimplementedProviderRecognizerComponent: RecognizeByName,
    }
}

type Node = ChainNode<MergeCx>;
type Cause = cargo_cgp_cause::Cause<MergeCx>;
type Causes = cargo_cgp_cause::Causes<MergeCx>;

/// `causes` folded into one set, one at a time.
fn causes_of(causes: impl IntoIterator<Item = Cause>) -> Causes {
    let mut merged = Causes::default();
    for cause in causes {
        MergeCx.add_cause(&mut merged, cause);
    }
    merged
}

/// A cause reaching the leaf `name` through the consumer trait `consumer` of `owner`: the shape one
/// member of a coalesced block contributes, each reaching the shared cause down its own chain.
fn cause_via(consumer: &str, name: &'static str, owner: &str) -> Cause {
    let leaf = SmallLeaf { name, hint: None };
    Cause {
        paths: vec![vec![
            Node::Hop(DepNode::Consumer {
                trait_ref: consumer.to_owned(),
                subject: Subject::Type(owner.to_owned()),
                is_context: true,
            }),
            Node::Leaf(leaf.clone()),
        ]],
        leaf,
    }
}

/// The hop an anchor heads a recovered chain with: the wrapper trait the programmer wrote.
fn wrapper_hop() -> DepNode {
    DepNode::Trait {
        trait_ref: "CanGreetChecked".to_owned(),
        subject: Subject::Type("App".to_owned()),
    }
}

/// A provider hop of `provider` on `App`.
fn provider_hop(provider: &str) -> Node {
    Node::Hop(DepNode::Provider {
        trait_ref: "Greeter".to_owned(),
        subject: Subject::Type("App".to_owned()),
        provider: provider.to_owned(),
    })
}

/// The sub-chain through `provider` to the leaf `name` with `hint`.
fn sub_chain(
    provider: &str,
    name: &'static str,
    hint: Option<&'static str>,
) -> (SmallLeaf, Vec<Node>) {
    let leaf = SmallLeaf { name, hint };
    (leaf.clone(), vec![provider_hop(provider), Node::Leaf(leaf)])
}

// Property: for all sub-chains over any leaf, each distinct leaf is one cause with every path that
//   reaches it, whose `help` facts are those that the context's reconciling keeps
//   (`Causes`'s invariant, and `CanReconcileCause`'s doc).
#[test]
fn causes_merge_over_the_contexts_leaf() {
    let causes = MergeCx.from_sub_chains([
        sub_chain("A", "name", Some("nmae")),
        sub_chain("B", "age", Some("aeg")),
        sub_chain("C", "name", Some("names")),
        sub_chain("D", "age", Some("aeg")),
    ]);

    let merged: Vec<_> = causes
        .iter()
        .map(|cause| (cause.leaf.name, cause.leaf.hint, cause.paths.len()))
        .collect();
    assert_eq!(merged, [("name", None, 2), ("age", Some("aeg"), 2)]);
}

// Property: a provider hop directly above a cause becomes a requirement exactly when the context
//   recognizes the cause as that provider's missing impl (`from_sub_chains`'s rewording).
#[test]
fn the_context_decides_which_hop_reads_as_a_requirement() {
    let causes = MergeCx.from_sub_chains([
        sub_chain("NotAGreeter", "NotAGreeter", None),
        sub_chain("Other", "elsewhere", None),
    ]);

    let is_requirement = |node: &Node| matches!(node, Node::Hop(DepNode::ProviderRequired { .. }));
    assert!(is_requirement(&causes[0].paths[0][0]));
    assert!(!is_requirement(&causes[1].paths[0][0]));
}

// Property: for all causes collected into a `Causes`, each distinct leaf appears once, holding
//   every path that reaches it (`Causes`'s invariant).
#[test]
fn the_same_leaf_reached_by_several_consumers_becomes_one_cause() {
    let causes = causes_of([
        cause_via("CanFoo", "name", "App"),
        cause_via("CanBar", "name", "App"),
        cause_via("CanBaz", "name", "App"),
    ]);

    // One cause per distinct leaf, holding every path that reaches it.
    assert_eq!(causes.len(), 1);
    assert_eq!(causes[0].paths.len(), 3);
}

// Property: for all causes with distinct leaves, collecting keeps one cause per leaf (`Causes`'s
//   invariant).
#[test]
fn distinct_leaves_stay_apart() {
    let causes = causes_of([
        cause_via("CanFoo", "name", "App"),
        cause_via("CanFoo", "age", "App"),
    ]);

    assert_eq!(causes.len(), 2);
}

// Property: for all causes, an exact repeat of a path is dropped when it is folded in
//   (`add_cause`'s doc).
#[test]
fn an_exact_repeat_of_a_path_is_dropped() {
    let cause = cause_via("CanFoo", "name", "App");
    let causes = causes_of([cause.clone(), cause]);

    assert_eq!(causes.len(), 1);
    assert_eq!(causes[0].paths.len(), 1);
}

// Property: for all sub-chains, `from_sub_chains` files the paths that reach one leaf under a
//   single cause.
#[test]
fn sub_chains_group_by_leaf() {
    let first = cause_via("CanFoo", "name", "App");
    let second = cause_via("CanBar", "name", "App");

    let causes = MergeCx.from_sub_chains([
        (first.leaf.clone(), first.paths[0].clone()),
        (second.leaf.clone(), second.paths[0].clone()),
    ]);

    assert_eq!(causes.len(), 1);
    assert_eq!(causes[0].paths.len(), 2);
}

/// The emitter's coalesced block and the by-component use-site anchor need union to be total and
/// normalizing, so a cause every member shares is stated once while keeping every member's route.
// Property: for all sets a and b, `union_causes([a, b])` holds one cause per distinct leaf of a and
//   b, with every path of either (`union_causes`'s doc).
#[test]
fn union_folds_shared_causes_and_keeps_every_route() {
    let left = causes_of([cause_via("CanFoo", "name", "App")]);
    let right = causes_of([
        cause_via("CanBar", "name", "App"),
        cause_via("CanBar", "age", "App"),
    ]);

    let merged = MergeCx.union_causes([left, right]);

    assert_eq!(merged.len(), 2);
    // The shared `name` cause keeps both consumers' routes.
    assert_eq!(merged[0].paths.len(), 2);
    assert_eq!(merged[1].paths.len(), 1);
}

// Property: for all a, b, and c, uniting the union of a and b with c equals uniting a with the
//   union of b and c (`union_causes`'s doc).
#[test]
fn union_is_associative() {
    let a = causes_of([cause_via("CanFoo", "name", "App")]);
    let b = causes_of([cause_via("CanBar", "name", "App")]);
    let c = causes_of([cause_via("CanBaz", "age", "App")]);

    let left = MergeCx.union_causes([MergeCx.union_causes([a.clone(), b.clone()]), c.clone()]);
    let right = MergeCx.union_causes([a, MergeCx.union_causes([b, c])]);

    assert_eq!(left, right);
}

// Property: for all causes and every hop h, each path of `headed_by(h)` starts with h
//   (`Causes::headed_by`'s doc).
#[test]
fn heading_a_hop_prefixes_every_path() {
    let causes = causes_of([
        cause_via("CanFoo", "name", "App"),
        cause_via("CanBar", "age", "App"),
    ]);

    let headed = causes.headed_by(&wrapper_hop());

    assert_eq!(headed.len(), 2);
    for cause in headed.iter() {
        for path in &cause.paths {
            assert_eq!(path.first(), Some(&Node::Hop(wrapper_hop())));
        }
    }
}

/// Heading commutes with the grouping, which is why `headed_by` needs no re-merge: a single
/// constant hop cannot change any leaf's identity. The two anchors that head a chain rely on this,
/// in opposite orders.
// Property: for all causes and every hop h, heading then grouping equals grouping then heading, so
//   `headed_by` needs no re-merge (`Causes::headed_by`'s doc).
#[test]
fn heading_commutes_with_grouping() {
    let causes = [
        cause_via("CanFoo", "name", "App"),
        cause_via("CanBar", "name", "App"),
    ];

    let grouped_first = causes_of(causes.clone()).headed_by(&wrapper_hop());
    let headed_first = causes_of(
        causes
            .into_iter()
            .flat_map(|cause| causes_of([cause]).headed_by(&wrapper_hop()).to_vec()),
    );

    assert_eq!(grouped_first, headed_first);
}
