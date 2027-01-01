//! The `root cause:` note body, rendered over one dependency graph.

use std::collections::HashSet;

use cargo_cgp_cause::{Cause, ChainNode, DependencyTreeLeaf, HasChainTypes, HasLeafType};
use cargo_cgp_graph::CanDrawGraph;
use cargo_cgp_leaf::{Leaf, RealLeaf};
use cgp::prelude::*;

/// The `root cause:` note(s) for a resolved failure. Every path of every cause is folded into one
/// [dependency graph](cargo_cgp_graph::DependencyGraph), which merges the nodes they share and
/// renders the whole as a `cargo tree`-style diagram; the heading then names the distinct root
/// cause(s) above it. The result is a single note (or none, for no causes), since the graph already
/// fuses what separate per-root blocks would keep apart.
///
/// `header_leaf` is the leaf the diagnostic's main message already states in full, if any: its lead
/// is then dropped so the note does not repeat the header. A caller that rewords the header itself,
/// as the emitter's coalesced block does, passes `None`: its header names the affected consumers
/// rather than the cause, so every lead is worth keeping.
///
/// The `seen` set is shared with the other notes of one compilation, so a subtree an earlier note
/// already drew is `(*)`-referenced here rather than repeated in full.
#[cgp_fn]
#[uses(CanDrawGraph, DependencyTreeLeaf, LeafLead, LeafList)]
#[use_type(HasLeafType.{Leaf = Leaf}, HasChainTypes.{open ChainNode})]
pub fn cause_notes(
    &self,
    causes: &[Cause<RealLeaf>],
    header_leaf: Option<&Leaf>,
    seen: &mut HashSet<ChainNode>,
) -> Vec<String> {
    if causes.is_empty() {
        return Vec::new();
    }
    let paths: Vec<Vec<ChainNode>> = causes
        .iter()
        .flat_map(|cause| cause.paths.iter().cloned())
        .collect();
    let graph = Self::graph_from_paths(&paths);

    // The distinct root causes, in first-seen order. Causes that read the same are named once, and
    // the graph shows the way to each.
    let mut leaves: Vec<&Leaf> = Vec::new();
    for cause in causes {
        let lead = self.dependency_tree_leaf(&cause.leaf);
        if !leaves
            .iter()
            .any(|leaf| self.dependency_tree_leaf(leaf) == lead)
        {
            leaves.push(&cause.leaf);
        }
    }

    // Every root of this graph was drawn by an earlier note, so eliding against that note has
    // nothing to *trim*, since it would remove the whole derivation and leave the block asserting a
    // cause with no account of where it came from. The cross-block elision exists to drop a long
    // shared tail hanging under a block's own distinct prefix; a block with no distinct prefix at
    // all is the degenerate case, not the case it was built for. Such a block has already survived
    // de-duplication, so it is a *different* failure that happens to run through ground another one
    // covered, and it earns its own chain: render it against a fresh set, ignoring what came
    // before. The cost is bounded: a wholly-contained graph is by construction no larger than the
    // one that contains it, and the nodes still join `seen`, so later notes elide against this
    // block as usual.
    let chain = if self.fully_elided_by(&graph, seen) {
        let mut fresh = HashSet::new();
        let rendered = self.render_graph(&graph, &mut fresh);
        seen.extend(fresh);
        rendered
    } else {
        self.render_graph(&graph, seen)
    };
    let note = match leaves.as_slice() {
        [only] => self
            .leaf_lead(only, header_leaf)
            .map(|lead| format!("{lead}\n{}", chain_heading(&chain)))
            .unwrap_or_else(|| chain_heading(&chain)),
        many => format!(
            "root causes:\n{}\n{}",
            self.leaf_list(many),
            chain_heading(&chain)
        ),
    };
    vec![note]
}

/// The `- [code] lead` bullet per distinct root cause, one per line, for a `root causes:` heading.
#[cgp_fn]
#[uses(DependencyTreeLeaf)]
#[use_type(HasLeafType.Leaf)]
fn leaf_list(&self, leaves: &[&Leaf]) -> String {
    leaves
        .iter()
        .map(|leaf| format!("  - {}", self.dependency_tree_leaf(leaf)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The `root cause: [code] lead` line for a single leaf, or `None` when the note should carry the
/// chain alone because the main message already states this very leaf: a rewritten mismatch header
/// naming the type, or a kept rustc header restating the ordinary bound the walk descended to.
///
/// The test is whether the header states *this* leaf, not what kind of leaf it is. Keying on the
/// kind instead would drop a mismatch's lead even under a header that never mentioned it, as the
/// emitter's coalesced block produces, where the header lists the affected consumers and the lead
/// is the only place above the tree the cause appears.
#[cgp_fn]
#[uses(HasLeafType<Leaf: PartialEq>, DependencyTreeLeaf)]
#[use_type(HasLeafType.Leaf)]
fn leaf_lead(&self, leaf: &Leaf, header_leaf: Option<&Leaf>) -> Option<String> {
    if header_leaf == Some(leaf) {
        return None;
    }
    Some(format!("root cause: {}", self.dependency_tree_leaf(leaf)))
}

/// The `this is required through the dependency chain:` heading with the rendered chain nested two
/// spaces beneath it.
fn chain_heading(chain: &str) -> String {
    format!(
        "this is required through the dependency chain:\n{}",
        indent_chain(chain)
    )
}

/// Indent every line of a rendered dependency chain by two spaces, so it nests under the heading.
fn indent_chain(chain: &str) -> String {
    chain
        .lines()
        .map(|line| format!("  {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}
