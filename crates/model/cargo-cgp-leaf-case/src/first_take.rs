//! The impls of [`FirstTake`] for a type-level list of cases.
//!
//! Property: for all lists, `classify_leaf_case` returns the first claim in the order of the list,
//!   and asks no case after the one that claims.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_facts::{HasProjectionMismatchType, HasTraitRefType, HasTyType};
use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;

use crate::{LeafCaseClassifier, LeafCaseClassifierComponent};

#[cgp_impl(FirstTake<Nil>)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
impl LeafCaseClassifier {
    fn classify_leaf_case(
        &self,
        _bound: TraitRef,
        _context: Ty,
        _parent: Option<TraitRef>,
        _mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        None
    }
}

#[cgp_impl(FirstTake<Cons<Head, Tail>>)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
#[use_provider(Head: LeafCaseClassifier)]
#[use_provider(FirstTake<Tail>: LeafCaseClassifier)]
impl<Head, Tail> LeafCaseClassifier {
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        context: Ty,
        parent: Option<TraitRef>,
        mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        match Head::classify_leaf_case(self, bound, context, parent, mismatch) {
            Some(claim) => Some(claim),
            None => FirstTake::<Tail>::classify_leaf_case(self, bound, context, parent, mismatch),
        }
    }
}
