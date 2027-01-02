//! The case of the search for a cause that a dispatched payload has.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasProjectionMismatchType, HasTraitRefType, HasTyType};
use cargo_cgp_leaf_case::{LeafCaseClassifier, LeafCaseClassifierComponent};
use cgp::core::field::impls::CanUpcast;
use cgp::prelude::*;

use crate::{CanNamePayloadCause, DispatchLeaf};

/// Takes the requirement that the payload of a dispatched variant implements the dispatched trait.
///
/// Precondition: a case before this one takes a mismatch on such a requirement, since this one does
/// not look at it.
#[cgp_impl(new ClassifyPayload)]
#[uses(CanNamePayloadCause)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier
where
    DispatchLeaf: CanUpcast<Leaf>,
{
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        context: Ty,
        parent: Option<TraitRef>,
        _mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let cause = self.payload_cause(bound, context, parent)?;
        Some(Claim::Take(cause.upcast(PhantomData::<Leaf>)))
    }
}
