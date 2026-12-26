//! The names of a definition, of a trait, and of a type, as facts.

use cargo_cgp_facts::{
    HasDefIdType, HasTyType, ItemNamer, ItemNamerComponent, TraitNamer, TraitNamerComponent,
    TypeNamer, TypeNamerComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

use crate::HasTcx;

/// Asks the compiler for the definition's name.
#[cgp_impl(new NameItemByDefId)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        self.tcx().item_name(item).to_string()
    }
}

/// The name of the trait `trait_did` as a message writes it: with the path of its module where
/// another item has the same name, as the compiler writes a type.
pub fn trait_name(tcx: TyCtxt<'_>, trait_did: DefId) -> String {
    tcx.def_path_str(trait_did)
}

/// Names the trait as the compiler prints its path, as [`trait_name`] does.
#[cgp_impl(new NameTraitByPath)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> TraitNamer {
    fn trait_name(&self, trait_did: DefId) -> String {
        trait_name(self.tcx(), trait_did)
    }
}

/// The name of the struct, enum, or union that `ty` is, or `None` for a type of another kind.
pub fn type_name(tcx: TyCtxt<'_>, ty: Ty<'_>) -> Option<String> {
    ty.ty_adt_def()
        .map(|def| tcx.item_name(def.did()).to_string())
}

/// Reads the name off the type's definition, as [`type_name`] does.
#[cgp_impl(new NameTypeByDefinition)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> TypeNamer {
    fn type_name(&self, ty: Ty) -> Option<String> {
        type_name(self.tcx(), ty)
    }
}
