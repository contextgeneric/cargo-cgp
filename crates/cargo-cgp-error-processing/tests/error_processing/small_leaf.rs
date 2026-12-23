//! The chain's types over a leaf of the tests' own, which show that the merge and the graph need no
//! more of a leaf than their contexts wire.

use std::collections::HashSet;

use cargo_cgp_error_processing::{
    CanDrawGraph as _, CanMergeCauses as _, CauseDescriber, CauseDescriberComponent,
    CauseReconciler, CauseReconcilerComponent, ChainNode, DepNode, FixClearer, FixClearerComponent,
    HasLeafType, LeafTypeProviderComponent, Subject, UnimplementedProviderRecognizer,
    UnimplementedProviderRecognizerComponent,
};
use cgp::prelude::*;

/// A root cause with one `help` fact, which is not part of its identity.
#[derive(Debug, Clone)]
struct SmallLeaf {
    name: &'static str,
    hint: Option<&'static str>,
}

impl PartialEq for SmallLeaf {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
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

/// A context that words a name as its leaf, and merges nothing.
struct WordCx;

/// Words a name as itself.
#[cgp_impl(new DescribeByName)]
impl CauseDescriber<String> {
    fn describe_cause(&self, cause: &String) -> String {
        cause.clone()
    }

    fn cause_code(&self, _cause: &String) -> &'static str {
        "NAME"
    }
}

delegate_components! {
    WordCx {
        LeafTypeProviderComponent: UseType<String>,
        CauseDescriberComponent: DescribeByName,
    }
}

// Property: a graph over any leaf ends each chain at the context's own wording of the leaf, its
//   code before its sentence (`dependency_tree_leaf`'s doc).
#[test]
fn a_graph_ends_at_the_contexts_wording_of_its_leaf() {
    let hop = ChainNode::<WordCx>::Hop(DepNode::Dispatch {
        method: "greet".to_owned(),
        variant: "Hello".to_owned(),
    });
    let paths = [vec![hop, ChainNode::<WordCx>::Leaf("a cause".to_owned())]];

    let drawn = WordCx.render_graph(&WordCx::graph_from_paths(&paths), &mut HashSet::new());

    insta::assert_snapshot!(drawn, @"
    [CGP-E105] the dispatch of `greet` to the variant `Hello`
    └─ [NAME] a cause
    ");
}
