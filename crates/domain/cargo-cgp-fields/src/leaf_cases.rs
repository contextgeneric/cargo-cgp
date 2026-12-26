//! The cases of the search for a cause that the fields of a struct have, and the cause that the
//! read of one states itself.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasObligationType, HasProjectionMismatchType, HasTraitRefType, HasTyType};
use cargo_cgp_leaf_case::{
    LeafCaseClassifier, LeafCaseClassifierComponent, OwnCauseFinder, OwnCauseFinderComponent,
};
use cgp::core::field::impls::CanUpcast;
use cgp::prelude::*;

use crate::{CanNameCopiedField, CanNameCopiedFieldMismatch, CanNameFieldCause, FieldLeaf};

/// Takes the read of a field by value where the field is of another type. The mismatch is on the
/// getter, so this case comes before the one of any other associated type.
#[cgp_impl(new ClassifyCopiedField)]
#[uses(CanNameCopiedFieldMismatch)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier
where
    FieldLeaf: CanUpcast<Leaf>,
{
    fn classify_leaf_case(
        &self,
        _bound: TraitRef,
        _context: Ty,
        _parent: Option<TraitRef>,
        mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let cause = FieldLeaf::FieldTypeMismatch(self.copied_field_type_mismatch(mismatch?)?);
        Some(Claim::Take(cause.upcast(PhantomData::<Leaf>)))
    }
}

/// Takes a requirement on a field that its tag names: the field is missing, lacks its derive, or is
/// of another type. A field that a builder does not hold yet has a case of its own, which comes
/// first.
#[cgp_impl(new ClassifyField)]
#[uses(CanNameFieldCause)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier
where
    FieldLeaf: CanUpcast<Leaf>,
{
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        _context: Ty,
        parent: Option<TraitRef>,
        mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let cause = self.field_cause(bound, parent, mismatch)?;
        Some(Claim::Take(cause.upcast(PhantomData::<Leaf>)))
    }
}

/// Finds the read of a field by a copy whose type is not `Copy`, as
/// [`copied_field_not_copy`](CanNameCopiedField::copied_field_not_copy) tells it.
#[cgp_impl(new FindCopiedFieldNotCopy)]
#[uses(CanNameCopiedField)]
#[use_type(HasLeafType.Leaf, HasTraitRefType.TraitRef, HasObligationType.Obligation)]
impl OwnCauseFinder
where
    FieldLeaf: CanUpcast<Leaf>,
{
    fn own_cause(
        &self,
        bound: TraitRef,
        parent: Option<TraitRef>,
        failing: &[Obligation],
    ) -> Option<Leaf> {
        let cause = self.copied_field_not_copy(bound, parent, failing)?;
        let cause = FieldLeaf::CopiedFieldNotCopy(cause);
        Some(cause.upcast(PhantomData::<Leaf>))
    }
}
