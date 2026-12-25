//! The component of one case, over the abstract types of a requirement.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasProjectionMismatchType, HasTraitRefType, HasTyType};
use cgp::prelude::*;

/// One case of the search for the cause that an unmet requirement is: the causes of one kind, which
/// a domain recognizes by what the requirement asks for.
#[cgp_component(LeafCaseClassifier)]
#[use_type(
    HasLeafType.Leaf,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.ProjectionMismatch,
)]
pub trait CanClassifyLeafCase {
    /// The cause that `bound` is, for a failure that is about `context` and under the obligation
    /// `parent`. With a `mismatch`, `bound` holds, and an associated type of it is another than the
    /// required one.
    ///
    /// `None` leaves the requirement to the next case. `Claim::Drop` says that it is no cause, and
    /// that no other case has one for it either.
    ///
    /// Precondition: without a `mismatch`, `bound` does not hold. The lifetimes of `context` are
    /// erased. A case can require more, such as that a case before it takes a mismatch.
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        context: Ty,
        parent: Option<TraitRef>,
        mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>>;
}
