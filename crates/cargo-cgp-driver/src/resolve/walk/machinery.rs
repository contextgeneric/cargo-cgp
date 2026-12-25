//! Recognizing the traits of CGP's own machinery, as facts.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cargo_cgp_item_names::{
    CAN_USE_COMPONENT_TRAIT, CGP_COMPONENT_CRATE, CGP_FIELD_CRATE, DELEGATE_COMPONENT_TRAIT,
    HAS_FIELD_TRAIT, IS_PROVIDER_FOR_TRAIT,
};
use cargo_cgp_walk::{
    FieldAccessRecognizer, FieldAccessRecognizerComponent, ProviderCheckRecognizer,
    ProviderCheckRecognizerComponent, RedirectLookupRecognizer, RedirectLookupRecognizerComponent,
    TableLookupRecognizer, TableLookupRecognizerComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::Ty;
use rustc_span::def_id::DefId;

use crate::resolve::label::redirect_lookup_args;
use crate::resolve::query::{HasTcx, is_cgp_item};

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

/// Recognizes `RedirectLookup` by its definition, as [`redirect_lookup_args`] does.
#[cgp_impl(new RecognizeRedirectLookup)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> RedirectLookupRecognizer {
    fn is_redirect_lookup(&self, ty: Ty) -> bool {
        redirect_lookup_args(self.tcx(), ty).is_some()
    }
}
