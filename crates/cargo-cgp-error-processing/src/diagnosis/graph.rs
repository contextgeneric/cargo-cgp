//! The dependency graph: a DAG assembled from root→leaf paths, rendered `cargo tree`-style.
//!
//! The resolver produces one path of [`ChainNode`](super::ChainNode)s per way a root cause is
//! reached. This module folds a set of such paths into a directed acyclic graph, merging every node
//! several paths reach in common by structural identity, and renders it. A node reached again is
//! drawn once and referenced with `(*)` (the convention `cargo tree` uses), so a shared dependency,
//! a diamond, a super-root, and independent chains converging on one leaf all render correctly. The
//! functions read the structured nodes and the context's wording of a leaf, and nothing else, so
//! every shape is unit-tested without a compiler.

use cgp::prelude::*;

/// The graph and its rendering, over the nodes of the context's chain.
#[cgp_module(CanDrawGraph)]
#[use_type(HasLeafType.Leaf, HasChainTypes.{open ChainNode})]
#[uses(HasLeafType<Leaf: Clone + Eq + Hash>, RenderNode)]
pub mod draw_graph {
    use std::collections::{HashMap, HashSet};
    use std::hash::Hash;

    use cargo_cgp_tree::{DependencyTree, render_dependency_forest};

    use crate::diagnosis::cause::HasLeafType;
    use crate::diagnosis::node::{ChainNode, HasChainTypes, RenderNode};

    /// A dependency DAG built from root→leaf paths. Nodes are deduplicated by structural identity,
    /// so a hop or leaf several paths share is one node with several parents and/or children; edges
    /// and path heads are kept in first-seen order for deterministic rendering.
    pub struct DependencyGraph {
        /// Every distinct node, indexed by id (insertion order).
        nodes: Vec<ChainNode>,
        /// Each node's dependency children, unique and in first-seen order.
        children: Vec<Vec<usize>>,
        /// Whether each node is ever some node's child: the complement of "is a top-level root".
        is_child: Vec<bool>,
        /// The head (first node) of each input path, unique and in first-seen order.
        heads: Vec<usize>,
    }

    /// Fold a set of root→leaf paths into the graph. A node equal to one already seen in *another*
    /// path reuses its id, so a dependency several paths share becomes one node (a diamond); each
    /// adjacent pair adds a child edge, and each path's first node is recorded as a head.
    ///
    /// A label that repeats *within a single path* is kept a distinct node, not merged. A linear
    /// descent can pass through two hops that render identically yet mean different things: a
    /// recursive `RedirectLookup` resolving `Outer` then `Inner`, say, whose label omits the key,
    /// and merging those would fold the spine into a false cycle. Only a genuine cross-path
    /// convergence merges.
    pub fn graph_from_paths(paths: &[Vec<ChainNode>]) -> DependencyGraph {
        let mut index: HashMap<ChainNode, usize> = HashMap::new();
        let mut nodes: Vec<ChainNode> = Vec::new();
        let mut children: Vec<Vec<usize>> = Vec::new();
        let mut is_child: Vec<bool> = Vec::new();
        let mut heads: Vec<usize> = Vec::new();

        for path in paths {
            // The ids already placed on *this* path, so a within-path label repeat is not merged
            // back onto an ancestor of itself.
            let mut used: Vec<usize> = Vec::new();
            let mut parent: Option<usize> = None;
            for node in path {
                let id = match index.get(node) {
                    Some(&existing) if !used.contains(&existing) => existing,
                    _ => {
                        nodes.push(node.clone());
                        children.push(Vec::new());
                        is_child.push(false);
                        let id = nodes.len() - 1;
                        // Register only the first occurrence of a label, so a later path still
                        // finds the canonical node; a within-path repeat stays unregistered and
                        // distinct.
                        index.entry(node.clone()).or_insert(id);
                        id
                    }
                };
                used.push(id);
                match parent {
                    None => {
                        if !heads.contains(&id) {
                            heads.push(id);
                        }
                    }
                    Some(parent) => {
                        if !children[parent].contains(&id) {
                            children[parent].push(id);
                        }
                        is_child[id] = true;
                    }
                }
                parent = Some(id);
            }
        }

        DependencyGraph {
            nodes,
            children,
            is_child,
            heads,
        }
    }

    /// Whether rendering against `seen` would say nothing new: every top-level root was already
    /// drawn elsewhere, so the whole diagram would collapse to `(*)` references.
    ///
    /// A caller uses this to render such a graph against a *fresh* set instead, so the block shows
    /// its own chain rather than a heading over a single pointer that promises a chain and delivers
    /// none. Eliding here would trim not a shared tail but the entire derivation, leaving the block
    /// asserting a cause with no account of where it came from. It reports the *whole* graph being
    /// redundant, not a subtree: a partly-elided graph still has its own hops to show and elides
    /// normally.
    pub fn fully_elided_by(&self, graph: &DependencyGraph, seen: &HashSet<ChainNode>) -> bool {
        let roots = self.roots(graph);
        !roots.is_empty()
            && roots
                .iter()
                // A childless root is a bare leaf, which is never elided, so it always renders.
                .all(|&root| !graph.children[root].is_empty() && seen.contains(&graph.nodes[root]))
    }

    /// The top-level roots: path heads that are not also some node's child. A head that appears
    /// inside another path (one consumer's chain running through another) is therefore not rendered
    /// as a second root, which is how subsumption falls out. Falls back to every head if that set
    /// is empty (a pathological all-cyclic input), so rendering never yields nothing.
    fn roots(&self, graph: &DependencyGraph) -> Vec<usize> {
        let roots: Vec<usize> = graph
            .heads
            .iter()
            .copied()
            .filter(|&head| !graph.is_child[head])
            .collect();
        if roots.is_empty() {
            graph.heads.clone()
        } else {
            roots
        }
    }

    /// Render the graph as one `cargo tree`-style diagram, with several roots as the branches of
    /// one root branch, and with no trailing newline (so a caller can drop it into a diagnostic
    /// note). The `seen` set outlives this graph, so a node some *earlier* graph already drew is
    /// `(*)`-referenced here instead of expanded again.
    ///
    /// See `cgp-knowledge-base/cargo-cgp/implementation/dependency-graph-rendering.md` for eliding
    /// across blocks.
    pub fn render_graph(&self, graph: &DependencyGraph, seen: &mut HashSet<ChainNode>) -> String {
        let mut expanded = vec![false; graph.nodes.len()];
        // Nodes this render draws are collected apart and folded into `seen` only at the end, so
        // within this render `seen` names *only* what earlier ones drew. That separation is
        // load-bearing: `seen` is keyed by node value, while a label repeating within a single path
        // is deliberately a distinct node (see `graph_from_paths`), so consulting a set this render
        // is also filling would mark the second occurrence `(*)` and fold a linear descent into a
        // false cycle. Within a render, only `expanded`, keyed by id, elides.
        let mut drawn: Vec<ChainNode> = Vec::new();
        let trees = self
            .roots(graph)
            .into_iter()
            .map(|root| self.expand(graph, root, &mut expanded, seen, &mut drawn))
            .collect::<Vec<_>>();
        let rendered = render_dependency_forest(&trees);
        seen.extend(drawn);
        rendered
    }

    /// The distinct terminal leaves reachable from `id`, in first-seen order, as render nodes. An
    /// elided branch bottoms out on them, so a chain whose middle was drawn in another note
    /// still ends at the root cause. Descent is bounded by a visited set, so a cyclic graph, which
    /// the resolver should never emit, but which the renderer promises to survive, terminates.
    fn leaves_below(&self, graph: &DependencyGraph, id: usize) -> Vec<DependencyTree> {
        let mut leaves = Vec::new();
        let mut visited = vec![false; graph.nodes.len()];
        let mut stack = vec![id];
        while let Some(current) = stack.pop() {
            if std::mem::replace(&mut visited[current], true) {
                continue;
            }
            if let ChainNode::Leaf(_) = &graph.nodes[current] {
                let rendered = self.render_node(&graph.nodes[current]);
                if !leaves.contains(&rendered) {
                    leaves.push(rendered);
                }
            }
            // Reversed, so the pop order matches the children's first-seen order.
            stack.extend(graph.children[current].iter().rev().copied());
        }
        leaves.into_iter().map(DependencyTree::leaf).collect()
    }

    /// Expand node `id` into a render tree, emitting a node with children whose subtree was already
    /// drawn, in this render or an earlier one, as a `(*)` reference; the `expanded` marks also
    /// stop a cycle.
    ///
    /// See `cgp-knowledge-base/cargo-cgp/implementation/dependency-graph-rendering.md` for the
    /// rendering rules.
    fn expand(
        &self,
        graph: &DependencyGraph,
        id: usize,
        expanded: &mut [bool],
        seen: &HashSet<ChainNode>,
        drawn: &mut Vec<ChainNode>,
    ) -> DependencyTree {
        let node = &graph.nodes[id];
        let label = self.render_node(node);

        let has_children = !graph.children[id].is_empty();
        if has_children && expanded[id] {
            // Already drawn *in this render*: the subtree, root cause and all, is visible above in
            // the same note, so the marker alone points at it.
            return DependencyTree::leaf(format!("{label} (*)"));
        }
        if has_children && seen.contains(node) {
            // Drawn by an *earlier* render, in another note the reader may not have to hand. The
            // intervening hops are elided, but the chain must still bottom out at the cause it
            // leads to: a chain that stops short of the root cause is the one thing it may never
            // do.
            return DependencyTree::node(format!("{label} (*)"), self.leaves_below(graph, id));
        }
        expanded[id] = true;
        if has_children {
            drawn.push(node.clone());
        }

        let kids = graph.children[id]
            .clone()
            .into_iter()
            .map(|child| self.expand(graph, child, expanded, seen, drawn))
            .collect();
        DependencyTree::node(label, kids)
    }
}
