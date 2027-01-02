//! How the wiring of a table can write the short name of an abstract type's key.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_import_paths::{import_path, is_in_scope_as, is_name_taken, name_in_module};
use cargo_cgp_rustc_wiring_entries::wiring_entries;
use cargo_cgp_wiring::{
    ShortNameFacts, ShortNamePlace, ShortNamePlacer, ShortNamePlacerComponent, place_short_name,
};
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::Symbol;
use rustc_span::def_id::{DefId, LocalDefId};

/// Reads the names in scope of the table's wiring, and searches the modules for a path.
#[cgp_impl(new ReadScopeOfWiring)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> ShortNamePlacer {
    fn short_name_place(&self, short_name: DefId, table: Ty) -> ShortNamePlace {
        short_name_place(self.tcx(), short_name, table)
    }
}

/// How a statement beside the wiring of `table` can write the alias `short_name`, as
/// [`CanPlaceShortName`](cargo_cgp_wiring::CanPlaceShortName) asks.
fn short_name_place<'tcx>(tcx: TyCtxt<'tcx>, short_name: DefId, table: Ty<'tcx>) -> ShortNamePlace {
    let Some(owner) = place_of_wiring(tcx, table) else {
        return ShortNamePlace::OutOfReach;
    };
    let own_name = tcx.item_name(short_name);
    let module = tcx.parent_module_from_def_id(owner);
    // A block around the owner can import the own name, and the module can have the alias under
    // another name.
    let own_in_scope = is_in_scope_as(tcx, short_name, own_name, owner).then_some(own_name);
    let names_in_scope = [own_in_scope, name_in_module(tcx, short_name, module)];
    let table_params = &tcx.generics_of(owner).own_params;
    place_short_name(ShortNameFacts {
        own_name: own_name.to_ident_string(),
        names_in_scope: names_in_scope
            .into_iter()
            .flatten()
            .map(Symbol::to_ident_string)
            .collect(),
        table_params: table_params
            .iter()
            .map(|param| param.name.to_ident_string())
            .collect(),
        path: import_path(tcx, short_name, module.to_local_def_id()),
        is_name_taken: is_name_taken(tcx, own_name, module),
    })
}

/// A definition of this crate that stands where the wiring of `table` does: its first entry here,
/// or the type itself. `None` when both belong to other crates.
fn place_of_wiring<'tcx>(tcx: TyCtxt<'tcx>, table: Ty<'tcx>) -> Option<LocalDefId> {
    wiring_entries(tcx, table)
        .find_map(|entry| entry.impl_did.as_local())
        .or_else(|| table.ty_adt_def()?.did().as_local())
}
