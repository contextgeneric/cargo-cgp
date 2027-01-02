//! The case of the search for a cause that a source error has.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasProjectionMismatchType, HasTraitRefType, HasTyType};
use cargo_cgp_leaf_case::{LeafCaseClassifier, LeafCaseClassifierComponent};
use cgp::core::field::impls::CanUpcast;
use cgp::prelude::*;

use crate::{CanNameSourceCause, ErrorLeaf};

/// Takes the requirement that a type has an error kind, such as the one that an error raiser has on
/// its source.
///
/// Precondition: a case before this one takes a mismatch on such a requirement, since this one does
/// not look at it.
#[cgp_impl(new ClassifySource)]
#[uses(CanNameSourceCause)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier
where
    ErrorLeaf: CanUpcast<Leaf>,
{
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        context: Ty,
        parent: Option<TraitRef>,
        _mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let cause = ErrorLeaf::SourceWithoutErrorKind(self.source_cause(bound, parent, context)?);
        Some(Claim::Take(cause.upcast(PhantomData::<Leaf>)))
    }
}
