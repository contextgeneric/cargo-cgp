//! The cases of the search for a cause that the fields of a struct have.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasProjectionMismatchType, HasTraitRefType, HasTyType};
use cargo_cgp_leaf_case::{LeafCaseClassifier, LeafCaseClassifierComponent};
use cgp::core::field::impls::CanUpcast;
use cgp::prelude::*;

use crate::{CanNameCopiedFieldMismatch, CanNameFieldCause, FieldLeaf};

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
