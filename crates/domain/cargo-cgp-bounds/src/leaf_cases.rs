//! The cases of the search for a cause that any requirement can be.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{CanReadFieldBound, HasProjectionMismatchType, HasTraitRefType, HasTyType};
use cargo_cgp_leaf_case::{LeafCaseClassifier, LeafCaseClassifierComponent};
use cgp::core::field::impls::CanUpcast;
use cgp::prelude::*;

use crate::{BoundLeaf, CanNameAssocTypeMismatch, CanNameOrdinaryBound};

/// Takes the mismatch of an associated type, and leaves one on `HasField`, whose `Value` is the
/// type of a field. A mismatch on a lookup that is a dead-end is dropped.
///
/// The requirement holds but for that type, so this case comes before those that say why a
/// requirement does not hold. The read of a field by value has a case of its own, which comes
/// first.
#[cgp_impl(new ClassifyAssocType)]
#[uses(CanReadFieldBound, CanNameAssocTypeMismatch)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier
where
    BoundLeaf: CanUpcast<Leaf>,
{
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        context: Ty,
        parent: Option<TraitRef>,
        mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let mismatch = mismatch?;
        if self.field_bound(bound).is_some() {
            return None;
        }
        let claim = self.assoc_type_mismatch(mismatch, context, parent);
        Some(claim.map(|cause| BoundLeaf::AssocTypeMismatch(cause).upcast(PhantomData::<Leaf>)))
    }
}

/// Takes any requirement as a cause of its own, so it comes last. A field by its position with
/// another type arrives here too, and reads as if the requirement did not hold.
#[cgp_impl(new ClassifyOrdinaryBound)]
#[uses(CanNameOrdinaryBound)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier
where
    BoundLeaf: CanUpcast<Leaf>,
{
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        _context: Ty,
        parent: Option<TraitRef>,
        _mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let cause = BoundLeaf::Bound(self.ordinary_bound(bound, parent));
        Some(Claim::Take(cause.upcast(PhantomData::<Leaf>)))
    }
}
