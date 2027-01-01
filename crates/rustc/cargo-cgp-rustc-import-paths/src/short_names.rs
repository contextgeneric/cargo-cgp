//! The short names of keys that a program can import, found by their name.

use cargo_cgp_facts::{
    BoundType, HasBoundTypeType, HasDefIdType, ShortNameFinder, ShortNameFinderComponent,
};
use cargo_cgp_item_names::is_short_name_path;
use cargo_cgp_rustc_components::bound_type;
use cargo_cgp_rustc_handle::{HasTcx, RustcFactTypes};
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Res};
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::DefId;

use crate::public_dependency_path;

/// The abstract types whose key has the short name `name`, in the module that `#[cgp_type]` names
/// by default: those of this crate, and then the public ones of the direct dependencies with what
/// they re-export, as far as [`public_dependency_path`] searches.
///
/// The names are compared first, so the compiler reads only the few aliases that fit.
pub fn short_names_called<'tcx>(
    tcx: TyCtxt<'tcx>,
    name: &str,
) -> Vec<BoundType<RustcFactTypes<'tcx>>> {
    let local = tcx
        .hir_crate_items(())
        .definitions()
        .map(|item| item.to_def_id())
        .filter(|&item| {
            tcx.def_kind(item) == DefKind::TyAlias
                && tcx.item_name(item).as_str() == name
                && tcx
                    .opt_item_name(tcx.parent(item))
                    .is_some_and(|module| is_short_name_path(module.as_str(), name))
        });
    let mut found: Vec<BoundType<RustcFactTypes<'tcx>>> =
        local.filter_map(|item| type_called(tcx, item)).collect();
    // The search goes through every module, since no item is the one that it looks for.
    public_dependency_path(tcx, |kind, module, module_name| {
        if kind == DefKind::Mod && is_short_name_path(module_name.as_str(), name) {
            let items = tcx.module_children(module).iter().filter_map(|child| {
                let Res::Def(DefKind::TyAlias, item) = child.res else {
                    return None;
                };
                (child.vis.is_public() && child.ident.name.as_str() == name).then_some(item)
            });
            for bound in items.filter_map(|item| type_called(tcx, item)) {
                if !found.contains(&bound) {
                    found.push(bound);
                }
            }
        }
        false
    });
    found
}

/// The abstract type whose key has the short name `alias`, or `None` when the alias is not one that
/// `#[cgp_type]` wrote for a key.
fn type_called(tcx: TyCtxt<'_>, alias: DefId) -> Option<BoundType<RustcFactTypes<'_>>> {
    let key = tcx.type_of(alias).instantiate_identity().skip_norm_wip();
    bound_type(tcx, key).filter(|bound| bound.short_name == Some(alias))
}

/// Searches the crate and the modules of its dependencies, as [`short_names_called`] does.
#[cgp_impl(new SearchShortNames)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasBoundTypeType.{open BoundType})]
impl<'tcx> ShortNameFinder {
    fn short_names_called(&self, name: &str) -> Vec<BoundType> {
        short_names_called(self.tcx(), name)
    }
}
