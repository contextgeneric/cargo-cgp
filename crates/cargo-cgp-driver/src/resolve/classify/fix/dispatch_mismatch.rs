//! What the search for the owner of a dispatched variant's associated type asks of the compiler.

use cargo_cgp_dispatch::{
    ProviderBoundReader, ProviderBoundReaderComponent, UseContextRecognizer,
    UseContextRecognizerComponent,
};
use cargo_cgp_facts::{HasObligationType, HasTraitRefType, HasTyType};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, USE_CONTEXT_TYPE};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, Upcast as _};

use crate::resolve::query::{HasTcx, is_cgp_item};

/// Reads the context off the bound's arguments.
#[cgp_impl(new ReadContextArgument)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
)]
impl<'tcx> ProviderBoundReader {
    fn provider_bound(&self, bound: TraitRef) -> Option<(Obligation, Ty)> {
        let tcx = self.tcx();
        let bound = tcx.erase_and_anonymize_regions(bound);
        // The context is the first type argument after `Self`: a component's lifetime parameters
        // sort ahead of it.
        let context = bound.args.types().nth(1)?;
        Some((ty::Binder::dummy(bound).upcast(tcx), context))
    }
}

/// Recognizes the provider by its definition.
#[cgp_impl(new RecognizeUseContextByDefId)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> UseContextRecognizer {
    fn is_use_context(&self, ty: Ty) -> bool {
        matches!(
            ty.kind(),
            ty::Adt(def, _)
                if is_cgp_item(self.tcx(), def.did(), USE_CONTEXT_TYPE, CGP_COMPONENT_CRATE)
        )
    }
}
