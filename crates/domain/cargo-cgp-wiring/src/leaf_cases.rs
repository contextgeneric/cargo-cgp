//! The case of the search for a cause that a lookup in a namespace has.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasProjectionMismatchType, HasTraitRefType, HasTyType};
use cargo_cgp_leaf_case::{LeafCaseClassifier, LeafCaseClassifierComponent};
use cgp::core::field::impls::CanUpcast;
use cgp::prelude::*;

use crate::{CanDecideNamespaceLookup, WiringLeaf};

/// Takes a lookup in a namespace that the lookup of a table led to, through a join or a loop. One
/// that the program writes as a bound is left for the case of an ordinary bound.
///
/// Precondition: a case before this one takes a mismatch on such a requirement, since this one does
/// not look at it.
#[cgp_impl(new ClassifyNamespaceLookup)]
#[uses(CanDecideNamespaceLookup)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier
where
    WiringLeaf: CanUpcast<Leaf>,
{
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        context: Ty,
        parent: Option<TraitRef>,
        _mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let cause = self.unmet_namespace_lookup(bound, context, parent)?;
        Some(Claim::Take(cause.upcast(PhantomData::<Leaf>)))
    }
}
