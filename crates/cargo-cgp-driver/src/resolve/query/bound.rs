//! The parts of a bound, as facts.

use cargo_cgp_facts::{
    BoundParts, BoundPartsReader, BoundPartsReaderComponent, HasBoundPartsType, HasDefIdType,
    HasTraitRefType, HasTyType,
};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty};
use rustc_span::def_id::DefId;

use crate::resolve::query::HasTcx;

/// Reads the trait and the type off the bound.
#[cgp_impl(new ReadBoundParts)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasBoundPartsType.{open BoundParts},
)]
impl<'tcx> BoundPartsReader {
    fn bound_parts(&self, bound: TraitRef) -> BoundParts {
        BoundParts {
            trait_did: bound.def_id,
            owner: self.tcx().erase_and_anonymize_regions(bound.self_ty()),
        }
    }
}
