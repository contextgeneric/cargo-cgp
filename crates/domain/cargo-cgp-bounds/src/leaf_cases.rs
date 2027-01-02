//! The cases of the search for a cause that any requirement can be.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{CanReadFieldBound, HasProjectionMismatchType, HasTraitRefType, HasTyType};
use cargo_cgp_leaf_case::{LeafCaseClassifier, LeafCaseClassifierComponent};
use cgp::core::field::impls::CanUpcast;
use cgp::prelude::*;

use crate::{
    AssocTypeMismatch, BoundLeaf, CanNameAbstractTypeBound, CanNameAssocTypeMismatch,
    CanNameOrdinaryBound, CanPrintBound,
};

/// Takes the mismatch of an associated type, and leaves one on `HasField`, whose `Value` is the
/// type of a field.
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
        _context: Ty,
        parent: Option<TraitRef>,
        mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let mismatch = mismatch?;
        if self.field_bound(bound).is_some() {
            return None;
        }
        let cause = BoundLeaf::AssocTypeMismatch(self.assoc_type_mismatch(mismatch, parent));
        Some(Claim::Take(cause.upcast(PhantomData::<Leaf>)))
    }
}

/// Takes any mismatch that is left, one on `HasField` included, so it comes after the case of a
/// field that its tag names. A tag that is a type of the program's own names no field, so the type
/// that is not the required one reads as the `Value` of `HasField`. The trait has its arguments
/// there, since the tag alone tells two such fields apart.
#[cgp_impl(new ClassifyRemainingMismatch)]
#[uses(CanNameAssocTypeMismatch, CanPrintBound)]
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
        mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let cause = BoundLeaf::AssocTypeMismatch(AssocTypeMismatch {
            trait_name: self.print_bound_trait(bound),
            ..self.assoc_type_mismatch(mismatch?, parent)
        });
        Some(Claim::Take(cause.upcast(PhantomData::<Leaf>)))
    }
}

/// Takes a bound that an abstract type requires of the type that a context binds it to. The case of
/// an ordinary bound would take it too, so this one comes before it.
#[cgp_impl(new ClassifyAbstractTypeBound)]
#[uses(CanNameAbstractTypeBound)]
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
        let cause = BoundLeaf::AbstractTypeBound(self.abstract_type_bound(bound, parent)?);
        Some(Claim::Take(cause.upcast(PhantomData::<Leaf>)))
    }
}

/// Takes any requirement as a cause of its own, so it comes last. It says that the requirement does
/// not hold, so each case of a mismatch comes before it.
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
