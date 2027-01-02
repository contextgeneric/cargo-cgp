//! What the walk finds below one node.

use std::collections::HashSet;
use std::hash::Hash;

use cargo_cgp_cause::{ChainNode, HasChainTypes, HasLeafType};
use cargo_cgp_facts::HasDefIdType;
use cargo_cgp_wiring_overflow::{OverflowReason, WiringOverflow};
use cgp::prelude::*;

use crate::{HasFingerprintType, LoopEnd, Stage, WalkEnd};

/// The result of a node, over the context's leaf and its fingerprints, in a module without
/// functions, so that what keeps a result needs these types and nothing else.
#[cgp_module(HasSubResultType)]
#[use_type(
    HasLeafType.Leaf,
    HasChainTypes.{open ChainNode},
    HasDefIdType.DefId,
    HasFingerprintType.Fingerprint,
)]
pub mod sub_result_types {
    use super::{
        ChainNode, HasChainTypes, HasDefIdType, HasFingerprintType, HasLeafType, HashSet, Stage,
        WalkEnd,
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
        /// The trait of the requirement that the leaf is about, by which causes are compared after
        /// the walk, when the types of the requirement are gone. Two causes with one trait can
        /// still be two mistakes, such as two fields that are missing.
        pub required: DefId,
        /// The stages of the nodes from this one down to the one that the cause was found at. The
        /// path leaves out some of these nodes, and says nothing of the definitions behind the
        /// others.
        pub route: Vec<Stage<DefId>>,
        /// Whether another round of a lookup that grows has the same cause, unchanged. Such a cause
        /// does not grow with the lookup, so it is a mistake of its own.
        pub recurs: bool,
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
        /// The first larger requirement of a lookup below the node that grows, when a guard cut
        /// one and found what grows. It stays where another end wins, such as that of a cycle,
        /// since the lookup grows all the same.
        pub growing: Option<String>,
        /// Whether a branch below the node ended at a type that an earlier error left unresolved.
        /// Nothing is known of what lies beyond it.
        pub unresolved: bool,
    }
}

// The ways to build a `SubResult`, on the item the module generates for it, since a module takes no
// impl block.
impl<Leaf, Node, DefId, Fingerprint: Copy + Eq + Hash>
    sub_result_types_types::SubResult<Leaf, Node, DefId, Fingerprint>
{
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
            growing: end.first_larger().map(str::to_owned),
            end,
            unresolved: false,
        }
    }

    /// A complete node that reaches no reportable cause (an impl matched with nothing to report).
    pub fn empty(self_fp: Fingerprint) -> Self {
        Self {
            causes: Vec::new(),
            reachable: HashSet::from([self_fp]),
            end: WalkEnd::Complete,
            growing: None,
            unresolved: false,
        }
    }

    /// A complete node on a type that an earlier error left unresolved. That error is the cause, so
    /// this node has none.
    pub fn at_type_error(self_fp: Fingerprint) -> Self {
        Self {
            unresolved: true,
            ..Self::empty(self_fp)
        }
    }

    /// A complete node whose one cause is `leaf`, about a requirement of the trait `required`, at
    /// the end of `path`; `reachable` holds the fingerprints of the obligations the path covers.
    /// The route is empty until the walk adds the stage of the node.
    pub fn cause(path: Vec<Node>, leaf: Leaf, required: DefId, reachable: &[Fingerprint]) -> Self {
        Self {
            causes: vec![sub_result_types_types::SubCause {
                leaf,
                path,
                required,
                route: Vec::new(),
                recurs: false,
            }],
            reachable: reachable.iter().copied().collect(),
            end: WalkEnd::Complete,
            growing: None,
            unresolved: false,
        }
    }

    /// Why the compiler reports an overflow on the requirement of this node.
    ///
    /// Postcondition: a walk that a guard cut never resolves, whatever else it found. A complete
    /// one without a cause, of which a branch ended at an unresolved type, follows from the error
    /// on that type. Any other walk gives `None`.
    pub fn overflow_reason(self) -> Option<OverflowReason> {
        match self.end {
            WalkEnd::Cut(overflow) => Some(OverflowReason::NeverResolves(overflow)),
            WalkEnd::Complete if self.unresolved && self.causes.is_empty() => {
                Some(OverflowReason::FollowsFromError)
            }
            WalkEnd::Complete | WalkEnd::GivenUp => None,
        }
    }
}
