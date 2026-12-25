//! What the walk finds below one node.

use std::collections::HashSet;
use std::hash::Hash;

use cargo_cgp_cause::{ChainNode, HasChainTypes, HasLeafType};
use cargo_cgp_walk::HasFingerprintType;
use cargo_cgp_wiring_overflow::WiringOverflow;
use cgp::prelude::*;

/// The result of a node, over the context's leaf and its fingerprints, in a module without
/// functions, so that what keeps a result needs these types and nothing else.
#[cgp_module(HasSubResultType)]
#[use_type(
    HasLeafType.Leaf,
    HasChainTypes.{open ChainNode},
    HasFingerprintType.Fingerprint,
)]
pub mod sub_result_types {
    use super::{
        ChainNode, HasChainTypes, HasFingerprintType, HasLeafType, HashSet, WiringOverflow,
    };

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
    /// obligation reachable within the subtree (for the reuse disjointness check), and whether any
    /// guard (the cycle guard or the depth cap) curtailed it: an incomplete subtree is never
    /// cached.
    #[derive(Debug, Clone)]
    pub struct SubResult {
        /// The subtree's root-cause sub-chains.
        pub causes: Vec<SubCause>,
        /// The fingerprints of every obligation reachable within the subtree.
        pub reachable: HashSet<Fingerprint>,
        /// Whether a guard curtailed the subtree, which keeps it and its ancestors out of the
        /// cache.
        pub incomplete: bool,
        /// Why a guard cut the subtree, when one did: the obligation met again (a cycle), or the
        /// depth cap reached without a repeat (a growing lookup). A wiring overflow is worded from
        /// it.
        pub cut: Option<WiringOverflow>,
    }
}

// The ways to build a `SubResult`, on the item the module generates for it, since a module takes no
// impl block.
impl<Leaf, Node, Fingerprint: Copy + Eq + Hash> __SubResult<Leaf, Node, Fingerprint> {
    /// A branch the cycle guard or depth cap cut, for `reason`: no causes, and flagged incomplete
    /// so it is never cached and taints every ancestor up the stack.
    pub fn cut(reason: WiringOverflow) -> Self {
        Self {
            causes: Vec::new(),
            reachable: HashSet::new(),
            incomplete: true,
            cut: Some(reason),
        }
    }

    /// A complete node that reaches no reportable cause (an impl matched with nothing to report).
    pub fn empty(self_fp: Fingerprint) -> Self {
        Self {
            causes: Vec::new(),
            reachable: HashSet::from([self_fp]),
            incomplete: false,
            cut: None,
        }
    }

    /// A complete node whose one cause is `leaf`, at the end of `path`; `reachable` holds the
    /// fingerprints of the obligations the path covers.
    pub fn cause(path: Vec<Node>, leaf: Leaf, reachable: &[Fingerprint]) -> Self {
        Self {
            causes: vec![__SubCause { path, leaf }],
            reachable: reachable.iter().copied().collect(),
            incomplete: false,
            cut: None,
        }
    }
}
