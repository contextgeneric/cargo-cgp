//! Which qualified type names are ambiguous, for the path strip to leave qualified.

use cargo_cgp_strip_paths::AmbiguousNames;
use rustc_hir::def::{Namespace, Res};
use rustc_hir::{ItemKind, Node, UseKind};
use rustc_middle::ty::TyCtxt;
use rustc_middle::ty::print::with_no_trimmed_paths;
use rustc_span::Symbol;
use rustc_span::def_id::{CRATE_DEF_ID, DefId, LocalDefId};

/// The names the crate glob-imports (the resolver's `glob_map`), each with the paths of the items
/// its globs bring in under that name, for [`AmbiguousNames::new`]. `None` until name resolution
/// has finished, which the frozen crate store marks.
///
/// Precondition: `read_glob_items` is set only once the HIR is built; reading a glob's target
/// module during name resolution would force lowering, which can emit a diagnostic while the lock
/// for another one is held. Without the items, each glob-imported name keeps no qualifier.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/path-strips.md` for how rustc's trimmed paths
/// decide which names are ambiguous.
pub fn ambiguous_type_names(tcx: TyCtxt<'_>, read_glob_items: bool) -> Option<AmbiguousNames> {
    if !tcx.untracked().cstore.is_frozen() {
        return None;
    }
    let mut names = Vec::new();
    for (&import, symbols) in &tcx.resolutions(()).glob_map {
        let module = read_glob_items
            .then(|| glob_target_module(tcx, import))
            .flatten();
        for &symbol in symbols {
            let paths = module
                .map(|module| glob_item_paths(tcx, module, symbol))
                .unwrap_or_default();
            names.push((symbol.to_string(), paths));
        }
    }
    Some(AmbiguousNames::new(names, root_names(tcx)))
}

/// The first segments of a path rustc prints from the crate root or from another crate: the names
/// of what the crate root declares, and the crates' names. An item that a `use` brings to the root
/// prints by the path of its declaration, so its name starts no path there.
fn root_names(tcx: TyCtxt<'_>) -> Vec<String> {
    let declared = tcx
        .module_children_local(CRATE_DEF_ID)
        .iter()
        .filter(|child| {
            let parent = child.res.opt_def_id().and_then(|did| tcx.opt_parent(did));
            parent.is_some_and(|parent| parent == CRATE_DEF_ID.to_def_id())
        })
        .map(|child| child.ident.name.to_string());
    let crates = tcx
        .crates(())
        .iter()
        .map(|&cnum| tcx.crate_name(cnum).to_string());
    declared.chain(crates).collect()
}

/// The module (or enum, or trait) the glob `use` item `import` imports from, read off its HIR path.
fn glob_target_module(tcx: TyCtxt<'_>, import: LocalDefId) -> Option<DefId> {
    let Node::Item(item) = tcx.hir_node_by_def_id(import) else {
        return None;
    };
    let ItemKind::Use(tree) = item.kind else {
        return None;
    };
    if !matches!(tree.kind, UseKind::Glob) {
        return None;
    }
    match tree.prefix.res.type_ns? {
        Res::Def(_, did) => Some(did),
        _ => None,
    }
}

/// The printed paths of the type-namespace items `module` exports under `symbol`, which a glob
/// import of `module` brings in.
fn glob_item_paths(tcx: TyCtxt<'_>, module: DefId, symbol: Symbol) -> Vec<String> {
    let children = match module.as_local() {
        Some(local) => tcx.module_children_local(local),
        None => tcx.module_children(module),
    };
    children
        .iter()
        .filter(|child| child.ident.name == symbol)
        .filter_map(|child| match child.res {
            Res::Def(kind, did) if kind.ns() == Some(Namespace::TypeNS) => {
                Some(with_no_trimmed_paths!(tcx.def_path_str(did)))
            }
            _ => None,
        })
        .collect()
}
