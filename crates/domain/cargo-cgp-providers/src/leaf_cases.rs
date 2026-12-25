//! The case of the search for a cause that a lookup in a wiring table has.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasProjectionMismatchType, HasTraitRefType, HasTyType};
use cargo_cgp_leaf_case::{LeafCaseClassifier, LeafCaseClassifierComponent};
use cargo_cgp_wiring::WiringLeaf;
use cgp::core::field::impls::CanUpcast;
use cgp::prelude::*;

use crate::{CanNameUnmetLookup, CanReadUnmetLookup, ProviderLeaf};

/// Takes every lookup in a wiring table, and drops one that is a dead-end. The trait of the lookup
/// has the form of a namespace as well, so this case comes before the one of a lookup in a
/// namespace.
///
/// Precondition: a case before this one takes a mismatch on such a requirement, since this one does
/// not look at it.
#[cgp_impl(new ClassifyUnmetLookup)]
#[uses(CanReadUnmetLookup, CanNameUnmetLookup)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier
where
    WiringLeaf: CanUpcast<Leaf>,
    ProviderLeaf: CanUpcast<Leaf>,
{
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        context: Ty,
        parent: Option<TraitRef>,
        _mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let lookup = self.unmet_lookup(bound, context, parent)?;
        Some(self.unmet_lookup_cause(&lookup))
    }
}
