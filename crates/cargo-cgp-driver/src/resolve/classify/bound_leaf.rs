//! Choosing the leaf an ordinary unmet bound is, over the facts the driver reads about it.

use cargo_cgp_error_processing::{BoundLeafFacts, BoundLeafShape, Leaf, bound_leaf_shape};
use rustc_middle::ty::{self, Ty, TyCtxt};

use crate::resolve::classify::{
    dispatch_step_fact, error_kind_under_raiser, fieldless_leaf, payload_leaf,
    source_without_error_kind_leaf,
};

/// The leaf that [`bound_leaf_shape`] reads the ordinary bound `leaf_ref` as, or `None` when it
/// reads it as an ordinary bound, which the caller words as [`Leaf::Bound`].
///
/// The facts are read from `leaf_ref` and `parent`, the obligation one hop above it, and the
/// shape's leaf is named from the walk's `context`.
pub fn bound_shape_leaf<'tcx>(
    tcx: TyCtxt<'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    context: Ty<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
) -> Option<Leaf> {
    let facts = BoundLeafFacts {
        dispatch_step: dispatch_step_fact(tcx, leaf_ref, parent),
        error_kind_under_raiser: error_kind_under_raiser(tcx, leaf_ref, parent),
    };
    match bound_leaf_shape(facts) {
        BoundLeafShape::PayloadWithoutTrait { variant } => {
            Some(payload_leaf(tcx, leaf_ref, context, variant))
        }
        BoundLeafShape::FieldlessVariant { variant } => {
            Some(fieldless_leaf(tcx, leaf_ref, context, variant))
        }
        BoundLeafShape::SourceWithoutErrorKind => {
            source_without_error_kind_leaf(tcx, leaf_ref, parent?)
        }
        BoundLeafShape::Ordinary => None,
    }
}
