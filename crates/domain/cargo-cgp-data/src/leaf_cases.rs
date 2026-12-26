//! The cases of the search for a cause that extensible data has.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasProjectionMismatchType, HasTraitRefType, HasTyType};
use cargo_cgp_fields::FieldLeaf;
use cargo_cgp_leaf_case::{LeafCaseClassifier, LeafCaseClassifierComponent};
use cgp::core::field::impls::CanUpcast;
use cgp::prelude::*;

use crate::{CanNameDataCause, CanNameUnknownField, CanNameUnsetRead, DataLeaf};

/// Takes the update or the read of a builder's field that the struct lacks, which is a cause of the
/// field. An update that finds its field in another state than it needs is left to
/// [`ClassifyDataBound`], and such a read to [`ClassifyUnsetField`].
#[cgp_impl(new ClassifyUnknownField)]
#[uses(CanNameUnknownField)]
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
        _parent: Option<TraitRef>,
        mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        if mismatch.is_some() {
            return None;
        }
        let cause = FieldLeaf::Field(self.unknown_field(bound)?);
        Some(Claim::Take(cause.upcast(PhantomData::<Leaf>)))
    }
}

/// Takes a requirement on extensible data that has a cause by [`data_cause`]: the state of a
/// builder or an extractor, a variant, or a trait that a derive alone implements.
///
/// [`data_cause`]: CanNameDataCause::data_cause
#[cgp_impl(new ClassifyDataBound)]
#[uses(CanNameDataCause)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier
where
    DataLeaf: CanUpcast<Leaf>,
{
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        _context: Ty,
        parent: Option<TraitRef>,
        mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let cause = self.data_cause(bound, parent, mismatch)?;
        Some(Claim::Take(cause.upcast(PhantomData::<Leaf>)))
    }
}

/// Takes the read of a field that a builder does not hold yet, or holds as optional. The struct
/// declares the field, so this case comes before the one of a field that is missing. A field of
/// another type is left to that case.
#[cgp_impl(new ClassifyUnsetField)]
#[uses(CanNameUnsetRead)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier
where
    DataLeaf: CanUpcast<Leaf>,
{
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        _context: Ty,
        _parent: Option<TraitRef>,
        mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        if mismatch.is_some() {
            return None;
        }
        let cause = self.unset_field_read(bound)?;
        Some(Claim::Take(cause.upcast(PhantomData::<Leaf>)))
    }
}
