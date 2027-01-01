//! The path a `use` imports an item by, read off the crates' public module trees.

use std::collections::{HashMap, HashSet, VecDeque};

use cargo_cgp_facts::{HasDefIdType, ImportPathFinder, ImportPathFinderComponent};
use cargo_cgp_item_names::CGP_MACRO_PRELUDE_MODULE;
use cargo_cgp_rustc_components::{key_modules_by_name, reexport};
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Res};
use rustc_middle::ty::print::{with_crate_prefix, with_no_trimmed_paths};
use rustc_middle::ty::{TyCtxt, Visibility};
use rustc_span::Symbol;
use rustc_span::def_id::{CRATE_DEF_ID, DefId, LocalDefId, ModId};

/// How deep the public module tree of a dependency is searched for an item's import path.
const IMPORT_PATH_DEPTH: usize = 6;

/// The path a `use` in the module `from` imports `def_id` by: for a local item the `crate::` path
/// of its declaration, and for an item of a dependency the shortest public path from a direct
/// dependency's root, following re-exports (`cgp::core::error::ErrorTypeProviderComponent`), never
/// through [`CGP_MACRO_PRELUDE_MODULE`]. The compiler's own path printing names a re-exported crate
/// by its crate name (`cgp::cgp_core::…`), which does not compile where the re-export renames it,
/// so the module tree is walked instead. `None` when no public path is found, and when `from`
/// cannot name the declaration of a local item, though a re-export may lead to it.
///
/// A local key of an abstract type has the path beside its trait, and its short name has the path
/// through the public module there. Neither path goes through the private module that `#[cgp_type]`
/// writes around both ([`key_modules_by_name`]).
pub fn import_path(tcx: TyCtxt<'_>, def_id: DefId, from: LocalDefId) -> Option<String> {
    if def_id.is_local() {
        return local_import_path(tcx, def_id, from);
    }
    let path = public_dependency_path(tcx, |_, child_did, _| child_did == def_id)?;
    let segments: Vec<&str> = path.iter().map(Symbol::as_str).collect();
    Some(segments.join("::"))
}

/// The path by which the module `from` imports the local item `def_id`, as [`import_path`] gives
/// it.
fn local_import_path(tcx: TyCtxt<'_>, def_id: DefId, from: LocalDefId) -> Option<String> {
    let path = |item| with_no_trimmed_paths!(with_crate_prefix!(tcx.def_path_str(item)));
    let Some(own) = key_modules_by_name(tcx, def_id) else {
        let visible = is_visible_in(tcx, tcx.opt_parent(def_id)?, tcx.visibility(def_id), from);
        return visible.then(|| path(def_id));
    };
    let around = tcx.opt_parent(own.private_module)?;
    // The macro exports the key itself, and the short name with its public module.
    let exported = if def_id == own.short_name {
        own.public_module
    } else {
        def_id
    };
    let export = reexport(tcx, exported, around)?;
    if !is_visible_in(tcx, around, export.vis, from) {
        return None;
    }
    let beside_trait = format!("{}::{}", path(around), export.ident);
    Some(if exported == def_id {
        beside_trait
    } else {
        format!("{beside_trait}::{}", tcx.item_name(def_id))
    })
}

/// Whether the module `from` can name, by its path, a name of visibility `visibility` that the
/// local definition `holder` has: modules alone lead to it, and `from` can see each of them and the
/// name. A name in the body of a function has no such path.
fn is_visible_in(
    tcx: TyCtxt<'_>,
    holder: DefId,
    visibility: Visibility<ModId>,
    from: LocalDefId,
) -> bool {
    let mut module = holder;
    let mut visible = visibility.is_accessible_from(from, tcx);
    while visible && tcx.def_kind(module) == DefKind::Mod {
        let Some(parent) = tcx.opt_parent(module) else {
            return true;
        };
        visible = tcx.visibility(module).is_accessible_from(from, tcx);
        module = parent;
    }
    false
}

/// The name of the crate that defines `def_id` when the crate exports it by no path: no module that
/// is public from the crate's root on holds it, at any depth, under any name. `None` for an item
/// that the crate exports, and for one of this crate.
pub fn hiding_crate(tcx: TyCtxt<'_>, def_id: DefId) -> Option<Symbol> {
    if def_id.is_local() {
        return None;
    }
    let mut modules = vec![def_id.krate.as_def_id()];
    let mut visited = HashSet::new();
    while let Some(module) = modules.pop() {
        if !visited.insert(module) {
            continue;
        }
        for child in tcx.module_children(module) {
            let Res::Def(kind, child_did) = child.res else {
                continue;
            };
            if !child.vis.is_public() {
                continue;
            }
            if child_did == def_id {
                return None;
            }
            if kind == DefKind::Mod {
                modules.push(child_did);
            }
        }
    }
    Some(tcx.crate_name(def_id.krate))
}

/// Whether exactly one path imports `def_id` into the module `from`, so an import of it leaves the
/// reader nothing to choose. The paths counted are those through the crate's own modules that
/// `from` can see, and the public paths from a direct dependency's root, following re-exports, as
/// far as [`import_path`] searches. A module two paths reach counts every item below it twice,
/// which is enough to tell one path from several, so each module is searched at most twice.
///
/// The private module that `#[cgp_type]` writes around a key and its short name
/// ([`key_modules_by_name`]) gives them no further path, since both are exported beside the trait.
pub fn has_one_import_path(tcx: TyCtxt<'_>, def_id: DefId, from: LocalDefId) -> bool {
    let dependency_roots = tcx
        .crates(())
        .iter()
        .filter(|&&cnum| {
            tcx.extern_crate(cnum)
                .is_some_and(|krate| krate.is_direct())
        })
        .map(|&cnum| cnum.as_def_id());
    let mut queue: VecDeque<(DefId, Vec<DefId>)> = std::iter::once(CRATE_DEF_ID.to_def_id())
        .chain(dependency_roots)
        .map(|root| (root, vec![root]))
        .collect();
    let private_module = key_modules_by_name(tcx, def_id).map(|own| own.private_module);
    let mut searched: HashMap<DefId, usize> = HashMap::new();
    let mut found = 0;
    while let Some((module, modules)) = queue.pop_front() {
        let times = searched.entry(module).or_default();
        if modules.len() > IMPORT_PATH_DEPTH || *times == 2 {
            continue;
        }
        *times += 1;
        let children = match module.as_local() {
            Some(local) => tcx.module_children_local(local),
            None => tcx.module_children(module),
        };
        for child in children {
            let visible = match module.as_local() {
                Some(_) => child.vis.is_accessible_from(from, tcx),
                None => child.vis.is_public(),
            };
            let Res::Def(kind, child_did) = child.res else {
                continue;
            };
            if !visible || child.ident.name.as_str() == CGP_MACRO_PRELUDE_MODULE {
                continue;
            }
            if child_did == def_id {
                found += 1;
                if found > 1 {
                    return false;
                }
            } else if kind == DefKind::Mod
                && Some(child_did) != private_module
                && !modules.contains(&child_did)
            {
                let mut child_modules = modules.clone();
                child_modules.push(child_did);
                queue.push_back((child_did, child_modules));
            }
        }
    }
    found == 1
}

/// The shortest public path, from a direct dependency's root and following re-exports, to an item
/// `wanted` accepts by its kind, its `DefId`, and the name it is exported under, never through
/// [`CGP_MACRO_PRELUDE_MODULE`]. The path starts with the name of the dependency. `None` when
/// `wanted` accepts no item that is public within the few levels of modules that are searched.
pub fn public_dependency_path(
    tcx: TyCtxt<'_>,
    mut wanted: impl FnMut(DefKind, DefId, Symbol) -> bool,
) -> Option<Vec<Symbol>> {
    let mut queue: VecDeque<(DefId, Vec<Symbol>)> = tcx
        .crates(())
        .iter()
        .filter(|&&cnum| {
            tcx.extern_crate(cnum)
                .is_some_and(|krate| krate.is_direct())
        })
        .map(|&cnum| (cnum.as_def_id(), vec![tcx.crate_name(cnum)]))
        .collect();
    let mut visited = HashSet::new();
    while let Some((module, path)) = queue.pop_front() {
        if path.len() > IMPORT_PATH_DEPTH || !visited.insert(module) {
            continue;
        }
        for child in tcx.module_children(module) {
            if !child.vis.is_public() {
                continue;
            }
            let Res::Def(kind, child_did) = child.res else {
                continue;
            };
            if child.ident.name.as_str() == CGP_MACRO_PRELUDE_MODULE {
                continue;
            }
            let mut child_path = path.clone();
            child_path.push(child.ident.name);
            if wanted(kind, child_did, child.ident.name) {
                return Some(child_path);
            }
            if kind == DefKind::Mod {
                queue.push_back((child_did, child_path));
            }
        }
    }
    None
}

/// Searches the modules of the crates for the item, as [`import_path`] does.
#[cgp_impl(new SearchModules)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ImportPathFinder {
    fn import_path(&self, item: DefId, owner: Option<DefId>) -> Option<String> {
        let tcx = self.tcx();
        let from = match owner {
            Some(owner) => tcx
                .parent_module_from_def_id(owner.as_local()?)
                .to_local_def_id(),
            None => CRATE_DEF_ID,
        };
        import_path(tcx, item, from)
    }
}
