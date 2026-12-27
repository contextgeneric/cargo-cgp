//! What the walk finds below one node.

use std::collections::HashSet;
use std::hash::Hash;

use cargo_cgp_cause::{ChainNode, HasChainTypes, HasLeafType};
use cargo_cgp_wiring_overflow::WiringOverflow;
use cgp::prelude::*;

use crate::{HasFingerprintType, LoopEnd, WalkEnd};

/// The result of a node, over the context's leaf and its fingerprints, in a module without
/// functions, so that what keeps a result needs these types and nothing else.
#[cgp_module(HasSubResultType)]
#[use_type(
    HasLeafType.Leaf,
    HasChainTypes.{open ChainNode},
    HasFingerprintType.Fingerprint,
)]
pub mod sub_result_types {
    use super::{ChainNode, HasChainTypes, HasFingerprintType, HasLeafType, HashSet, WalkEnd};

    /// One root-cause sub-chain of a node's subtree: the classified leaf and the node chain from
    /// this node down to it (node-rooted: this node's own hop first, the terminal leaf node last),
    /// so a parent reuses it by prepending its own hop and the root groups it into a `Cause` by
    /// leaf.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SubCause {
        /// The classified leaf the sub-chain ends at.
        pub leaf: Leaf,
        /// The nodes from this node's own hop down to the leaf's node.
        pub path: Vec<ChainNode>,
    }

    /// The owned result of resolving one node's subtree: its sub-causes, the fingerprints of every
    /// obligation reachable within the subtree (for the reuse disjointness check), and how the walk
    /// below it ended: only a complete subtree is cached.
    #[derive(Debug, Clone)]
    pub struct SubResult {
        /// The subtree's root-cause sub-chains.
        pub causes: Vec<SubCause>,
        /// The fingerprints of every obligation reachable within the subtree.
        pub reachable: HashSet<Fingerprint>,
        /// How the walk below the node ended. Any end but a complete one keeps the subtree and its
        /// ancestors out of the cache.
        pub end: WalkEnd,
    }
}

// The ways to build a `SubResult`, on the item the module generates for it, since a module takes no
// impl block.
impl<Leaf, Node, Fingerprint: Copy + Eq + Hash> __SubResult<Leaf, Node, Fingerprint> {
    /// A branch that a guard cut, for `reason`: no causes, and an end that keeps it and every
    /// ancestor up the stack out of the cache.
    pub fn cut(reason: WiringOverflow) -> Self {
        Self::stopped(WalkEnd::Cut(reason))
    }

    /// A branch that reached a limit of the walk, without a sign that it grows. It is kept out of
    /// the cache as a cut one is.
    pub fn given_up() -> Self {
        Self::stopped(WalkEnd::GivenUp)
    }

    /// A branch that would start one more round of a loop that the walk has met, which ended as
    /// `end` there. A cut names no lookup here, since the first one in the loop came before it.
    pub fn stopped_at_known_loop(end: LoopEnd) -> Self {
        match end {
            LoopEnd::GivenUp => Self::given_up(),
            LoopEnd::Grows => Self::cut(WiringOverflow::Growing {
                larger: None,
                growing: None,
            }),
        }
    }

    /// A branch that the walk did not follow, which ended as `end`.
    fn stopped(end: WalkEnd) -> Self {
        Self {
            causes: Vec::new(),
            reachable: HashSet::new(),
            end,
        }
    }

    /// A complete node that reaches no reportable cause (an impl matched with nothing to report).
    pub fn empty(self_fp: Fingerprint) -> Self {
        Self {
            causes: Vec::new(),
            reachable: HashSet::from([self_fp]),
            end: WalkEnd::Complete,
        }
    }

    /// A complete node whose one cause is `leaf`, at the end of `path`; `reachable` holds the
    /// fingerprints of the obligations the path covers.
    pub fn cause(path: Vec<Node>, leaf: Leaf, reachable: &[Fingerprint]) -> Self {
        Self {
            causes: vec![__SubCause { path, leaf }],
            reachable: reachable.iter().copied().collect(),
            end: WalkEnd::Complete,
        }
    }
}
