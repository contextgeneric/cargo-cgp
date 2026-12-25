//! What the decision on the components that a wired type provides asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cargo_cgp_providers::{ProvidedTraitFinder, ProvidedTraitFinderComponent};
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, Upcast as _};
use rustc_span::def_id::DefId;

use crate::resolve::query::holds;

/// Searches every trait, and asks the trait solver about one.
#[cgp_impl(new SearchEveryTrait)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> ProvidedTraitFinder {
    fn traits_with_one_parameter(&self) -> Vec<DefId> {
        let tcx = self.tcx();
        // `Self` is a parameter of the trait too.
        tcx.all_traits_including_private()
            .filter(|&trait_did| tcx.generics_of(trait_did).own_params.len() == 2)
            .collect()
    }

    fn provides(&self, provider: Ty, trait_did: DefId, context: Ty) -> bool {
        let tcx = self.tcx();
        let applied = ty::TraitRef::new(tcx, trait_did, [provider, context]);
        holds(tcx, ty::Binder::dummy(applied).upcast(tcx))
    }
}
