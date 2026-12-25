//! The generic parameters of a trait, as a fact.

use cargo_cgp_facts::{HasDefIdType, TraitParam, TraitParamLister, TraitParamListerComponent};
use cgp::prelude::*;
use rustc_middle::ty;
use rustc_span::def_id::DefId;

use crate::resolve::query::HasTcx;

/// Reads the trait's own generics.
#[cgp_impl(new ReadTraitGenerics)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> TraitParamLister {
    fn trait_params(&self, trait_did: DefId) -> Vec<TraitParam> {
        // The parameters begin with `Self`.
        let params = self.tcx().generics_of(trait_did).own_params.iter().skip(1);
        params
            .map(|param| TraitParam {
                name: param.name.to_string(),
                is_type: matches!(param.kind, ty::GenericParamDefKind::Type { .. }),
            })
            .collect()
    }
}
