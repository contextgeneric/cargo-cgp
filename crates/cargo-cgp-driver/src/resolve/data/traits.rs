//! Which traits are CGP's extensible-data traits, and which of their obligations are plumbing.

use cargo_cgp_facts::{
    DataDeriveNamer, DataDeriveNamerComponent, DataTraitRecognizer, DataTraitRecognizerComponent,
    HasDefIdType,
};
use cargo_cgp_item_names::{
    CGP_BASE_TYPES_CRATE, CGP_FIELD_CRATE, CGP_FIELD_EXTRA_CRATE, CONS_TYPE, DATA_DERIVES,
    EITHER_TYPE, FIELD_ACCESS_TRAITS, NIL_TYPE, VOID_TYPE,
};
use cgp::prelude::*;
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::def_id::DefId;

use crate::resolve::query::{HasTcx, is_cgp_item};

/// Whether `did` is one of CGP's extensible-data traits: a trait the `cgp-field` or
/// `cgp-field-extra` crate defines (the builders, extractors, casts, and their optional and
/// defaulted forms). The walk descends into such a trait's impl, so a data operation's failure
/// reaches the presence-marker bound behind it.
pub fn is_data_trait(tcx: TyCtxt<'_>, did: DefId) -> bool {
    matches!(
        tcx.crate_name(did.krate).as_str(),
        CGP_FIELD_CRATE | CGP_FIELD_EXTRA_CRATE
    )
}

/// Whether `did` is one of CGP's extensible-data *operations*: a [data trait](is_data_trait) other
/// than the field-access traits (`HasField` and its kin), which read or write one field of a value
/// rather than operate on a whole record or enum. The data-call anchor takes a call to one.
pub fn is_data_operation(tcx: TyCtxt<'_>, did: DefId) -> bool {
    is_data_trait(tcx, did)
        && !FIELD_ACCESS_TRAITS
            .iter()
            .any(|name| is_cgp_item(tcx, did, name, CGP_FIELD_CRATE))
}

/// Whether `pred` is a data trait's recursion over a type-level list: an obligation of a data trait
/// whose `Self` is a `Cons`, `Nil`, `Either`, or `Void` cell, such as `CanBuildFrom`'s
/// `FieldsBuilder` over a record's field list or a cast's `FieldsExtractor` over an enum's
/// variants. The recursion is how the operation visits each field in turn, not a step the reader
/// took, so its hops are dropped from the tree and the field or variant it reaches is named by the
/// leaf.
pub fn is_data_list_recursion<'tcx>(tcx: TyCtxt<'tcx>, pred: ty::PolyTraitClause<'tcx>) -> bool {
    let trait_ref = pred.skip_binder().trait_ref;
    if !is_data_trait(tcx, trait_ref.def_id) {
        return false;
    }
    let ty::Adt(def, _) = trait_ref.self_ty().kind() else {
        return false;
    };
    let did = def.did();
    is_cgp_item(tcx, did, CONS_TYPE, CGP_BASE_TYPES_CRATE)
        || is_cgp_item(tcx, did, NIL_TYPE, CGP_BASE_TYPES_CRATE)
        || is_cgp_item(tcx, did, EITHER_TYPE, CGP_FIELD_CRATE)
        || is_cgp_item(tcx, did, VOID_TYPE, CGP_FIELD_CRATE)
}

/// The derive that implements the data trait `did`, when `did` is one only a derive implements
/// (`HasFields`, `HasExtractor`, `HasBuilder`, `FromVariant`, and their borrowed forms), so a type
/// lacking it is missing that derive.
pub fn data_derive(tcx: TyCtxt<'_>, did: DefId) -> Option<&'static str> {
    DATA_DERIVES
        .iter()
        .find(|(trait_name, _)| is_cgp_item(tcx, did, trait_name, CGP_FIELD_CRATE))
        .map(|&(_, derive)| derive)
}

/// Recognizes a trait by the crate that defines it, as [`is_data_trait`] does.
#[cgp_impl(new RecognizeByFieldCrates)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> DataTraitRecognizer {
    fn is_data_trait(&self, trait_did: DefId) -> bool {
        is_data_trait(self.tcx(), trait_did)
    }
}

/// Looks the trait up in the list of what each derive implements, as [`data_derive`] does.
#[cgp_impl(new LookUpDerive)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> DataDeriveNamer {
    fn data_derive(&self, trait_did: DefId) -> Option<&'static str> {
        data_derive(self.tcx(), trait_did)
    }
}
