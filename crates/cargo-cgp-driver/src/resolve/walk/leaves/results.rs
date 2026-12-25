//! Building the sub-result of a node that ends a path: a terminal leaf, a cause, or a projection
//! mismatch.

use cgp::prelude::*;

/// Ending a path of the walk at a node.
#[cgp_module(CanEndPath)]
#[use_type(
    HasObligationType.Obligation,
    HasTraitRefType.TraitRef,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasProjectionMismatchType.{open ProjectionMismatch},
    HasLeafType.Leaf,
    HasChainTypes.{open ChainNode},
    HasFingerprintType.Fingerprint,
    HasSubResultType.{open SubResult},
)]
#[uses(
    HasLeafType<Leaf: Clone>,
    CanBuildObligation,
    CanFingerprint,
    CanLabelObligation,
    CanRecognizeOpenType,
    CanRecognizeTypeError,
    CanClassifyLeafCase
)]
pub mod end_path {
    use cargo_cgp_cause::{ChainNode, DepNode, HasChainTypes, HasLeafType};
    use cargo_cgp_claim::Claim;
    use cargo_cgp_facts::{
        CanBuildObligation, HasDefIdType, HasObligationType, HasProjectionMismatchType,
        HasTraitRefType, HasTyType, ProjectionMismatch,
    };
    use cargo_cgp_leaf_case::CanClassifyLeafCase;
    use cargo_cgp_walk::{
        CanFingerprint, CanLabelObligation, CanRecognizeOpenType, CanRecognizeTypeError,
        HasFingerprintType,
    };

    use crate::resolve::walk::{HasSubResultType, SubResult};

    /// Build the sub-result for a terminal leaf `leaf_ref` (a `HasField`, an impl-less bound, or a
    /// foreign bound with nothing to follow). Drops a leaf still carrying a call-site placeholder
    /// (an unknowable `_: Send`) and a non-reportable plumbing dead-end, in both cases as a
    /// complete no-cause result. Not cached: the classification reads `parent`, which lies outside
    /// the leaf.
    pub fn terminal_result(
        &self,
        erased: Obligation,
        leaf_ref: TraitRef,
        parent: Option<TraitRef>,
        context: Ty,
        self_fp: Fingerprint,
    ) -> SubResult {
        // A leaf still carrying one of the seed's unknown-parameter placeholders (the call-site
        // anchor's stand-in for a call's inferred input) is a bound on a type the recovery could
        // not know, so it is dropped rather than reported as a fabricated `_: Send`.
        if self.holds_open_type(erased) {
            return SubResult::empty(self_fp);
        }
        // A path that bottoms out on pure wiring plumbing (a routing dead-end) is not a root cause,
        // so it is dropped. The last case takes any bound, so the list never leaves one unclaimed.
        let Some(Claim::Take(leaf)) = self.classify_leaf_case(leaf_ref, context, parent, None)
        else {
            return SubResult::empty(self_fp);
        };
        // A seed that is itself the cause (a data operation with no impl at all, such as a finalize
        // on a builder with a field unset) heads the chain with its own step, so the chain names
        // the operation the cause is about rather than restating the cause alone.
        let hop = parent
            .is_none()
            .then(|| self.label_obligation(erased, context))
            .flatten();
        SubResult::cause(Self::path_to_cause(hop, &leaf), leaf, &[self_fp])
    }

    /// Build the sub-result for a cause the node itself states, already classified as `leaf`: the
    /// node is a chain hop (its label, when it has one) and `leaf` ends the path.
    pub fn cause_result(
        &self,
        erased: Obligation,
        context: Ty,
        leaf: Leaf,
        self_fp: Fingerprint,
    ) -> SubResult {
        let path = Self::path_to_cause(self.label_obligation(erased, context), &leaf);
        SubResult::cause(path, leaf, &[self_fp])
    }

    /// Build the sub-result for a projection mismatch: the impl matched with every trait-clause
    /// holding, but an associated type it projects through carries the wrong type. The node itself
    /// becomes a chain hop (its label) and the projection's own trait ref is the terminal leaf,
    /// carrying the mismatch. `parent_ref` (the node's own trait) is that leaf's parent.
    ///
    /// A mismatch over every lifetime, as `for<'a> Self: HasPart<&'a str, Part = u8>` gives, breaks
    /// the precondition of `obligation_of`, which panics. The emitter then shows rustc's own
    /// diagnostic.
    pub fn projection_result(
        &self,
        erased: Obligation,
        parent_ref: TraitRef,
        context: Ty,
        mismatch: ProjectionMismatch,
        self_fp: Fingerprint,
    ) -> SubResult {
        let leaf_ref = mismatch.trait_ref;
        let leaf_poly = self.obligation_of(leaf_ref);
        if self.holds_open_type(leaf_poly) || self.holds_type_error(leaf_poly) {
            return SubResult::empty(self_fp);
        }
        let claim = self.classify_leaf_case(leaf_ref, context, Some(parent_ref), Some(&mismatch));
        let Some(Claim::Take(leaf)) = claim else {
            return SubResult::empty(self_fp);
        };
        // The leaf's own obligation is covered too, so a reuse of this node is checked against it.
        let path = Self::path_to_cause(self.label_obligation(erased, context), &leaf);
        SubResult::cause(path, leaf, &[self_fp, self.fingerprint(leaf_poly)])
    }

    /// The path from a node to its own cause `leaf`, through `hop`, the node's own step, when it
    /// has one.
    fn path_to_cause(hop: Option<DepNode>, leaf: &Leaf) -> Vec<ChainNode> {
        hop.map(ChainNode::Hop)
            .into_iter()
            .chain([ChainNode::Leaf(leaf.clone())])
            .collect()
    }
}
