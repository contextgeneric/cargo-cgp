//! The dependency graph over a leaf of the tests' own, which shows that it needs no more of a leaf
//! than its context wires.

use std::collections::HashSet;

use cargo_cgp_cause::{
    CauseDescriber, CauseDescriberComponent, ChainNode, DepNode, LeafTypeProviderComponent,
};
use cargo_cgp_error_processing::CanDrawGraph as _;
use cgp::prelude::*;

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
