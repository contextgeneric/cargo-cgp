//! Recognizing the traits of CGP's own machinery, as facts.

use cargo_cgp_facts::{HasDefIdType, HasObligationType};
use cargo_cgp_item_names::{
    CAN_USE_COMPONENT_TRAIT, CGP_COMPONENT_CRATE, CGP_FIELD_CRATE, DELEGATE_COMPONENT_TRAIT,
    HAS_FIELD_MUT_TRAIT, HAS_FIELD_TRAIT, IS_PROVIDER_FOR_TRAIT,
};
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cargo_cgp_walk::{
    FieldAccessRecognizer, FieldAccessRecognizerComponent, FieldReadFinder,
    FieldReadFinderComponent, ProviderCheckRecognizer, ProviderCheckRecognizerComponent,
    TableLookupRecognizer, TableLookupRecognizerComponent,
};
use cgp::prelude::*;
use rustc_middle::ty;
use rustc_span::def_id::DefId;

/// Recognizes `DelegateComponent` by its definition.
#[cgp_impl(new RecognizeDelegateComponent)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> TableLookupRecognizer {
    fn is_table_lookup(&self, trait_did: DefId) -> bool {
        is_cgp_item(
            self.tcx(),
            trait_did,
            DELEGATE_COMPONENT_TRAIT,
            CGP_COMPONENT_CRATE,
        )
    }
}

/// Recognizes the two checks by their definitions.
#[cgp_impl(new RecognizeCheckTraits)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ProviderCheckRecognizer {
    fn is_provider_check(&self, trait_did: DefId) -> bool {
        [IS_PROVIDER_FOR_TRAIT, CAN_USE_COMPONENT_TRAIT]
            .iter()
            .any(|name| is_cgp_item(self.tcx(), trait_did, name, CGP_COMPONENT_CRATE))
    }
}

/// Recognizes `HasField` by its definition.
#[cgp_impl(new RecognizeHasField)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> FieldAccessRecognizer {
    fn is_field_access(&self, trait_did: DefId) -> bool {
        is_cgp_item(self.tcx(), trait_did, HAS_FIELD_TRAIT, CGP_FIELD_CRATE)
    }
}

/// Reads `HasField` off the supertraits of `HasFieldMut`.
#[cgp_impl(new ReadFieldSupertrait)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>})]
impl<'tcx> FieldReadFinder {
    fn field_read(&self, change: Obligation) -> Option<Obligation> {
        let tcx = self.tcx();
        let is_field_trait = |trait_did, name| is_cgp_item(tcx, trait_did, name, CGP_FIELD_CRATE);
        if !is_field_trait(change.def_id(), HAS_FIELD_MUT_TRAIT) {
            return None;
        }
        let trait_ref = change.map_bound(|change| change.trait_ref);
        let supertraits = tcx.explicit_super_clauses_of(change.def_id()).skip_binder();
        supertraits
            .iter()
            .filter_map(|(clause, _)| {
                clause
                    .instantiate_supertrait(tcx, trait_ref)
                    .as_trait_clause()
            })
            .find(|required| is_field_trait(required.def_id(), HAS_FIELD_TRAIT))
    }
}
