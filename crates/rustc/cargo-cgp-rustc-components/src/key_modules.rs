//! The modules that `#[cgp_type]` writes for the key of an abstract type.

use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, IS_TYPE_COMPONENT_TRAIT};
use cargo_cgp_rustc_handle::find_cgp_trait;
use rustc_hir::def::{DefKind, Res};
use rustc_middle::middle::resolve::ModChild;
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::DefId;

/// The modules that `#[cgp_type]` writes for a key: a private one with the key, and inside it a
/// public one with the key's short name. The macro re-exports the key and the public module beside
/// the trait, and a program names neither item through the private one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyModules {
    /// The private module, such as `__has_scalar_type`.
    pub private_module: DefId,
    /// The public module inside it, such as `scalar_type_provider`.
    pub public_module: DefId,
    /// The alias of the key that has the name of the abstract type, such as `Scalar`.
    pub short_name: DefId,
}

/// The modules that `#[cgp_type]` wrote for the key `key`, whatever their names, or `None` when
/// `key` is not the key of an abstract type or stands beside its trait, as with `cgp` 0.8.0.
///
/// Three facts tell such a key: it has the marker `IsTypeComponent`, a module beside it holds an
/// alias of it, and the module around both re-exports the key and that module, each under its own
/// name. So `None` is also the answer for a key that the body of a function declares.
pub fn key_modules(tcx: TyCtxt<'_>, key: DefId) -> Option<KeyModules> {
    let private_module = tcx.opt_parent(key)?;
    let around = tcx.opt_parent(private_module)?;
    if [private_module, around]
        .iter()
        .any(|&holder| tcx.def_kind(holder) != DefKind::Mod)
        || reexport(tcx, key, around).is_none()
        || !has_type_marker(tcx, key)
    {
        return None;
    }
    module_children(tcx, private_module)
        .iter()
        .filter_map(|child| match child.res {
            Res::Def(DefKind::Mod, module) => Some(module),
            _ => None,
        })
        .filter(|&module| reexport(tcx, module, around).is_some())
        .find_map(|module| {
            let short_name = alias_of_key(tcx, module, key)?;
            Some(KeyModules {
                private_module,
                public_module: module,
                short_name,
            })
        })
}

/// The modules of the key that `item` names, as [`key_modules`] gives them, where `item` is the key
/// itself or its short name. `None` for any other item.
pub fn key_modules_by_name(tcx: TyCtxt<'_>, item: DefId) -> Option<KeyModules> {
    if tcx.def_kind(item) != DefKind::TyAlias {
        return key_modules(tcx, item);
    }
    let key = tcx.type_of(item).skip_binder().ty_adt_def()?.did();
    key_modules(tcx, key).filter(|own| own.short_name == item)
}

/// The re-export of `item`, under its own name, in the module `around`.
pub fn reexport(tcx: TyCtxt<'_>, item: DefId, around: DefId) -> Option<&ModChild> {
    let name = tcx.item_name(item);
    module_children(tcx, around)
        .iter()
        .find(|child| child.ident.name == name && child.res.opt_def_id() == Some(item))
}

/// The alias in the module `module` that stands for the struct `key`, whatever arguments it has.
fn alias_of_key(tcx: TyCtxt<'_>, module: DefId, key: DefId) -> Option<DefId> {
    module_children(tcx, module)
        .iter()
        .find_map(|child| match child.res {
            Res::Def(DefKind::TyAlias, alias) if names_key(tcx, alias, key) => Some(alias),
            _ => None,
        })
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
