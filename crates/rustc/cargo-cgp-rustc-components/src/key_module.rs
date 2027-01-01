//! The module that `#[cgp_type]` writes for the key of an abstract type.

use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, IS_TYPE_COMPONENT_TRAIT};
use cargo_cgp_rustc_handle::find_cgp_trait;
use rustc_hir::def::{DefKind, Res};
use rustc_middle::middle::resolve::ModChild;
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::DefId;

/// The module that `#[cgp_type]` writes for a key, which holds the key and its short name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyModule {
    /// The module, such as `scalar_type_provider`.
    pub module: DefId,
    /// The alias of the key that has the name of the abstract type, such as `Scalar`.
    pub short_name: DefId,
}

/// The module that `#[cgp_type]` wrote for the key `key`, whatever its name, or `None` when `key`
/// is not the key of an abstract type or stands beside its trait, as with `cgp` 0.8.0.
///
/// Three facts tell such a module: it declares a type with the marker `IsTypeComponent`, it holds
/// an alias of that type, and the module around it re-exports the type under its own name. So
/// `None` is also the answer for a key that the body of a function declares.
pub fn key_module(tcx: TyCtxt<'_>, key: DefId) -> Option<KeyModule> {
    let module = tcx.opt_parent(key)?;
    let around = tcx.opt_parent(module)?;
    if [module, around]
        .iter()
        .any(|&holder| tcx.def_kind(holder) != DefKind::Mod)
        || reexport_of_key(tcx, key, around).is_none()
        || !has_type_marker(tcx, key)
    {
        return None;
    }
    let short_name = module_children(tcx, module)
        .iter()
        .find_map(|child| match child.res {
            Res::Def(DefKind::TyAlias, alias) if names_key(tcx, alias, key) => Some(alias),
            _ => None,
        })?;
    Some(KeyModule { module, short_name })
}

/// The re-export of `key`, under its own name, in the module `around`.
pub fn reexport_of_key(tcx: TyCtxt<'_>, key: DefId, around: DefId) -> Option<&ModChild> {
    let name = tcx.item_name(key);
    module_children(tcx, around)
        .iter()
        .find(|child| child.ident.name == name && child.res.opt_def_id() == Some(key))
}

/// The names that the module `module` of this crate or another gives to others.
fn module_children(tcx: TyCtxt<'_>, module: DefId) -> &[ModChild] {
    match module.as_local() {
        Some(local) => tcx.module_children_local(local),
        None => tcx.module_children(module),
    }
}

/// Whether the struct `key` has the marker `IsTypeComponent`, which `#[cgp_type]` gives a key.
pub fn has_type_marker(tcx: TyCtxt<'_>, key: DefId) -> bool {
    let marker = find_cgp_trait(tcx, IS_TYPE_COMPONENT_TRAIT, CGP_COMPONENT_CRATE);
    marker.is_some_and(|marker| {
        tcx.all_impls(marker).any(|impl_did| {
            let marked = tcx.type_of(impl_did).skip_binder().ty_adt_def();
            marked.is_some_and(|marked| marked.did() == key)
        })
    })
}

/// Whether the alias `alias` stands for the struct `key`, whatever arguments it has.
fn names_key(tcx: TyCtxt<'_>, alias: DefId, key: DefId) -> bool {
    let named = tcx.type_of(alias).skip_binder().ty_adt_def();
    named.is_some_and(|named| named.did() == key)
}
