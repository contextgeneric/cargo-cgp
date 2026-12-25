//! Finding what the `use` items of a module import.

use rustc_hir::def::{DefKind, Res};
use rustc_hir::{ItemKind, UseKind, UseTree};
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::{DefId, LocalModId};

/// Whether a `use` item of `module` imports `marker` by name, or, with `globs`, also through a
/// glob of a module that declares or re-exports it.
pub fn module_imports(tcx: TyCtxt<'_>, module: LocalModId, marker: DefId, globs: bool) -> bool {
    tcx.hir_get_module(module)
        .0
        .item_ids
        .iter()
        .any(|&item_id| {
            let ItemKind::Use(tree) = tcx.hir_item(item_id).kind else {
                return false;
            };
            use_tree_imports(tcx, &tree, marker, globs)
        })
}

/// Whether the `use` tree imports `marker` by name, or, with `globs`, through a glob of a module
/// that declares or re-exports it, searching each list `{a, b}` the tree holds.
fn use_tree_imports(tcx: TyCtxt<'_>, tree: &UseTree<'_>, marker: DefId, globs: bool) -> bool {
    if let UseKind::Nested { items } = tree.kind {
        return items
            .iter()
            .any(|(item, ..)| use_tree_imports(tcx, item, marker, globs));
    }
    let Some(Res::Def(kind, did)) = tree.prefix.res.type_ns else {
        return false;
    };
    match tree.kind {
        UseKind::Single(_) => did == marker,
        UseKind::Glob if globs && kind == DefKind::Mod => {
            let children = match did.as_local() {
                Some(local) => tcx.module_children_local(local),
                None => tcx.module_children(did),
            };
            children
                .iter()
                .any(|child| child.res.opt_def_id() == Some(marker))
        }
        UseKind::Glob | UseKind::Nested { .. } => false,
    }
}
