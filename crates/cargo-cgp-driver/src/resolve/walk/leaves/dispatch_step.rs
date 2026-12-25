//! What the step of a dispatch walk adds to the chains below it.

use cgp::prelude::*;

/// Naming the variant that a dispatch walk tries, on the chains below its step.
#[cgp_module(CanNameDispatchStep)]
#[use_type(
    HasObligationType.Obligation,
    HasTraitRefType.TraitRef,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasBoundPartsType.{open BoundParts},
    HasLeafType.Leaf,
    HasChainTypes.{open ChainNode},
    HasFingerprintType.Fingerprint,
    HasSubResultType.{open SubCause, open SubResult},
)]
#[uses(
    CanJudgeObligation,
    CanReadDispatchWalk,
    CanReadDispatchStep,
    CanRecognizeNil,
    CanNameFieldlessVariant<Leaf>
)]
pub mod name_dispatch_step {
    use cargo_cgp_cause::{
        CanNameFieldlessVariant, ChainNode, DepNode, HasChainTypes, HasLeafType,
    };
    use cargo_cgp_facts::{
        BoundParts, CanReadDispatchStep, CanReadDispatchWalk, CanRecognizeNil, HasBoundPartsType,
        HasDefIdType, HasObligationType, HasTraitRefType, HasTyType,
    };
    use cargo_cgp_walk::HasFingerprintType;

    use crate::resolve::walk::{CanJudgeObligation, HasSubResultType, SubCause, SubResult};

    /// The hop of a dispatch walk's step `pred` into `child`: the dispatch of the walk's method to
    /// the step's variant, when `child` is the variant's own bound rather than the walk's next
    /// step, or `None` otherwise, so a chain names only the variant whose bound fails.
    pub fn dispatch_hop(&self, pred: Obligation, child: Obligation) -> Option<DepNode> {
        let trait_of = |obligation| self.asked_parts(obligation).trait_did;
        if trait_of(child) == trait_of(pred) {
            return None;
        }
        self.dispatch_step_hop(pred)
    }

    /// The hop of the dispatch walk's step `pred`, the dispatch of the walk's method to the step's
    /// variant, or `None` when `pred` is not a walk's step.
    pub fn dispatch_step_hop(&self, pred: Obligation) -> Option<DepNode> {
        let step = self.asked_parts(pred);
        let method = self.dispatch_walk_method(step.trait_did)?;
        let (variant, _) = self.dispatch_step_payload(step.owner)?;
        Some(DepNode::Dispatch { method, variant })
    }

    /// The fieldless variant that `step`, a dispatch walk's step, tries: a variant whose payload is
    /// `Nil`. `None` for a variant with a payload, and for any other obligation.
    pub fn fieldless_step_variant(&self, step: Obligation) -> Option<String> {
        let (variant, payload) = self.dispatch_step_payload(self.asked_parts(step).owner)?;
        self.is_nil(payload).then_some(variant)
    }

    /// `cause`, a sub-cause below a dispatch step to the fieldless variant `variant`, with each
    /// hop's empty lists written as the `Nil` payload, and the variant named on a leaf whose path
    /// ends in `Nil`. The variant is a fact for a `help`, so the leaf that ends the sub-cause's
    /// path goes without it: the merge of causes clears that leaf of such facts.
    pub fn below_fieldless_variant(&self, cause: &mut SubCause, variant: &str) {
        self.name_fieldless_variant(&mut cause.leaf, variant);
        for node in &mut cause.path {
            if let ChainNode::Hop(hop) = node {
                hop.write_empty_lists_as_nil();
            }
        }
    }

    /// `result` with the dispatch hop of `erased` before each cause, when `erased` is a dispatch
    /// walk's step whose cause is its own, such as its variant's associated type, rather than a
    /// child's.
    pub fn with_own_dispatch_hop(&self, erased: Obligation, mut result: SubResult) -> SubResult {
        if let Some(hop) = self.dispatch_step_hop(erased) {
            for cause in &mut result.causes {
                cause.path.insert(0, ChainNode::Hop(hop.clone()));
            }
        }
        result
    }
}
