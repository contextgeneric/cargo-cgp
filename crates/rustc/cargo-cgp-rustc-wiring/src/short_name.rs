//! How the wiring of a table can write the short name of an abstract type's key.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_import_paths::{import_path, is_in_scope_as, is_name_taken, name_in_module};
use cargo_cgp_rustc_wiring_entries::wiring_entries;
use cargo_cgp_wiring::{ShortNamePlace, ShortNamePlacer, ShortNamePlacerComponent};
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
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
    // A parameter of the table hides an item of the same name from its statements.
    let parameters = &tcx.generics_of(owner).own_params;
    let is_hidden = |name| parameters.iter().any(|parameter| parameter.name == name);
    if is_in_scope_as(tcx, short_name, own_name, owner) && !is_hidden(own_name) {
        return ShortNamePlace::InScope(own_name.to_ident_string());
    }
    let module = tcx.parent_module_from_def_id(owner);
    if let Some(name) = name_in_module(tcx, short_name, module)
        && !is_hidden(name)
    {
        return ShortNamePlace::InScope(name.to_ident_string());
    }
    let Some(path) = import_path(tcx, short_name, module.to_local_def_id()) else {
        return ShortNamePlace::OutOfReach;
    };
    if is_hidden(own_name) || is_name_taken(tcx, own_name, module) {
        ShortNamePlace::ByPath(path)
    } else {
        ShortNamePlace::Import {
            name: own_name.to_ident_string(),
            path,
        }
    }
}

/// A definition of this crate that stands where the wiring of `table` does: its first entry here,
/// or the type itself. `None` when both belong to other crates.
fn place_of_wiring<'tcx>(tcx: TyCtxt<'tcx>, table: Ty<'tcx>) -> Option<LocalDefId> {
    wiring_entries(tcx, table)
        .find_map(|entry| entry.impl_did.as_local())
        .or_else(|| table.ty_adt_def()?.did().as_local())
}
