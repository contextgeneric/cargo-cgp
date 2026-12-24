//! The names of a definition and of a type, as facts.

use cargo_cgp_facts::{
    HasDefIdType, HasTyType, ItemNamer, ItemNamerComponent, TypeNamer, TypeNamerComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

use crate::resolve::query::HasTcx;

/// Asks the compiler for the definition's name.
#[cgp_impl(new NameItemByDefId)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        self.tcx().item_name(item).to_string()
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
