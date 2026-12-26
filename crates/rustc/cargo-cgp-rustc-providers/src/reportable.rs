//! Reading an unmet `DelegateComponent`, and the name of the trait above it.

use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DELEGATE_COMPONENT_TRAIT};
use cargo_cgp_providers::{
    HasUnmetLookupType, TraitNamer, TraitNamerComponent, UnmetLookup, UnmetLookupReader,
    UnmetLookupReaderComponent,
};
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty};
use rustc_span::def_id::DefId;

/// Reads the table and the key off a bound on `DelegateComponent`.
#[cgp_impl(new ReadDelegateBound)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasUnmetLookupType.{open UnmetLookup},
)]
impl<'tcx> UnmetLookupReader {
    fn unmet_lookup(
        &self,
        bound: TraitRef,
        context: Ty,
        parent: Option<TraitRef>,
    ) -> Option<UnmetLookup> {
        let tcx = self.tcx();
        is_cgp_item(
            tcx,
            bound.def_id,
            DELEGATE_COMPONENT_TRAIT,
            CGP_COMPONENT_CRATE,
        )
        .then(|| UnmetLookup {
            lookup_trait: bound.def_id,
            owner: tcx.erase_and_anonymize_regions(bound.self_ty()),
            // `DelegateComponent<Key>`: the arguments are `[Self, Key]`.
            key: bound.args.type_at(1),
            context,
            parent,
        })
    }
}

/// Asks the compiler for the name of the obligation's trait.
#[cgp_impl(new NameTraitOfObligation)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>})]
impl<'tcx> TraitNamer {
    fn trait_name(&self, obligation: TraitRef) -> String {
        self.tcx().item_name(obligation.def_id).to_string()
    }
}
