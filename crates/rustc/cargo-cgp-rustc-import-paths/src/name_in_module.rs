//! The name by which a module has an item, read off its declarations and its `use` items.

use cargo_cgp_facts::{HasDefIdType, ScopeNamer, ScopeNamerComponent};
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Namespace, Res};
use rustc_hir::{ItemKind, UseKind, UseTree};
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::{DefId, LocalDefId, LocalModId};
use rustc_span::{Symbol, kw};

/// The name by which `module` has the type, the trait, or the module `item` in scope: that of its
/// declaration there, that of a `use`, or the one that a glob brings in, through as many globs as
/// it takes. `None` when the module has no name for it, as after `use … as _`.
///
/// A name that the module gives to something else itself hides one from a glob. The names of the
/// prelude are left out, and so are those that only the body of a function has.
///
/// The search goes through each module once. So `None` is also the answer when two globs lead to
/// one module, and the first of them goes through a module that hides the name.
pub fn name_in_module(tcx: TyCtxt<'_>, item: DefId, module: LocalModId) -> Option<Symbol> {
    search(tcx, item, module, module.to_local_def_id(), &mut Vec::new())
}

/// The name by which `module` gives `item` to a glob in the module `from`, or has it itself when
/// the two are one. `searched` holds the modules that the search went through, since globs can
/// lead back to where they started.
fn search(
    tcx: TyCtxt<'_>,
    item: DefId,
    module: LocalModId,
    from: LocalDefId,
    searched: &mut Vec<LocalModId>,
) -> Option<Symbol> {
    if searched.contains(&module) {
        return None;
    }
    searched.push(module);
    let names = module_names(tcx, module);
    let visible = |by: LocalDefId| tcx.local_visibility(by).is_accessible_from(from, tcx);
    let mut written = names.written.iter();
    if let Some(&(name, _, _)) =
        written.find(|&&(name, did, by)| did == item && name != kw::Underscore && visible(by))
    {
        return Some(name);
    }
    names.globs.iter().find_map(|&(target, by)| {
        if !visible(by) {
            return None;
        }
        let name = match target.as_local() {
            Some(local) => search(tcx, item, LocalModId::new_unchecked(local), from, searched)?,
            None => foreign_name(tcx, item, target)?,
        };
        let hidden = names.written.iter().any(|&(other, _, _)| other == name);
        (!hidden).then_some(name)
    })
}

/// The first name under which the module `module` of another crate makes `item` public.
fn foreign_name(tcx: TyCtxt<'_>, item: DefId, module: DefId) -> Option<Symbol> {
    let mut children = tcx.module_children(module).iter();
    let found = children.find(|child| {
        child.vis.is_public()
            && child.res.opt_def_id() == Some(item)
            && child.ident.name != kw::Underscore
    });
    Some(found?.ident.name)
}

/// What a module says of the names of types in its scope, each with the item that says so, whose
/// visibility decides who sees the name.
#[derive(Default)]
struct ModuleNames {
    /// Each name that a declaration or a `use` writes, with what it stands for.
    written: Vec<(Symbol, DefId, LocalDefId)>,
    /// The modules that a glob imports.
    globs: Vec<(DefId, LocalDefId)>,
}

/// The names that `module` writes, and the modules whose names it takes over, in the order of its
/// items.
fn module_names(tcx: TyCtxt<'_>, module: LocalModId) -> ModuleNames {
    let mut names = ModuleNames::default();
    for &item_id in tcx.hir_get_module(module).0.item_ids {
        let item = tcx.hir_item(item_id);
        let by = item.owner_id.def_id;
        if let ItemKind::Use(tree) = item.kind {
            add_use_tree(&tree, by, &mut names);
        } else if tcx.def_kind(by).ns() == Some(Namespace::TypeNS)
            && let Some(ident) = item.kind.ident()
        {
            names.written.push((ident.name, by.to_def_id(), by));
        }
    }
    names
}

/// Add what the `use` tree `tree`, the item `by`, imports.
fn add_use_tree(tree: &UseTree<'_>, by: LocalDefId, names: &mut ModuleNames) {
    if let UseKind::Nested { items } = tree.kind {
        for (item, _, by) in items {
            add_use_tree(item, *by, names);
        }
        return;
    }
    let Some(Res::Def(kind, did)) = tree.prefix.res.type_ns else {
        return;
    };
    match tree.kind {
        UseKind::Single(name) => names.written.push((name.name, did, by)),
        UseKind::Glob if kind == DefKind::Mod => names.globs.push((did, by)),
        UseKind::Glob | UseKind::Nested { .. } => {}
    }
}

/// Reads the module around the owner, as [`name_in_module`] does, and writes the name as an
/// identifier.
#[cgp_impl(new ReadModuleNames)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ScopeNamer {
    fn name_in_scope(&self, item: DefId, owner: DefId) -> Option<String> {
        let tcx = self.tcx();
        let module = tcx.parent_module_from_def_id(owner.as_local()?);
        name_in_module(tcx, item, module).map(|name| name.to_ident_string())
    }
}
