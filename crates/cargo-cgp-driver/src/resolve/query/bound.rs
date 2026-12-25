//! The parts of a bound, and the obligation that it holds, as facts.

use cargo_cgp_facts::{
    BoundParts, BoundPartsReader, BoundPartsReaderComponent, HasBoundPartsType, HasDefIdType,
    HasObligationType, HasTraitRefType, HasTyType, ObligationBuilder, ObligationBuilderComponent,
    ProviderContextReader, ProviderContextReaderComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, Upcast as _};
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

/// Reads the context off the bound's arguments.
#[cgp_impl(new ReadContextArgument)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>}, HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>})]
impl<'tcx> ProviderContextReader {
    fn provider_context(&self, bound: TraitRef) -> Option<Ty> {
        // The context is the first type argument after `Self`: a component's lifetime parameters
        // sort ahead of it.
        let context = bound.args.types().nth(1)?;
        Some(self.tcx().erase_and_anonymize_regions(context))
    }
}

/// Puts the bound into a binder without a lifetime.
#[cgp_impl(new BindBound)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
)]
impl<'tcx> ObligationBuilder {
    fn obligation_of(&self, bound: TraitRef) -> Obligation {
        let bound = self.tcx().erase_and_anonymize_regions(bound);
        ty::Binder::dummy(bound).upcast(self.tcx())
    }
}
