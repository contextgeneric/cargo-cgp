//! The names by which a module and the blocks in it have an item, read off their declarations and
//! their `use` items.

use cargo_cgp_facts::{
    HasDefIdType, NameScopeChecker, NameScopeCheckerComponent, ScopeNamer, ScopeNamerComponent,
};
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Namespace, Res};
use rustc_hir::{ItemId, ItemKind, Node, StmtKind, UseKind, UseTree};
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
    let from = module.to_local_def_id();
    search(tcx, item, None, module, from, &mut Vec::new())
}

/// Whether `name` stands for the type, the trait, or the module `item` where the definition `owner`
/// is declared: in the blocks around it, from the inside out, and then in its module.
///
/// The innermost of them that writes the name decides. A name of the prelude does not count, and
/// neither does one that only a macro or a path brings along. As for [`name_in_module`], a name
/// behind two globs can be missed.
pub fn is_in_scope_as(tcx: TyCtxt<'_>, item: DefId, name: Symbol, owner: LocalDefId) -> bool {
    let module = tcx.parent_module_from_def_id(owner);
    let from = module.to_local_def_id();
    let around = tcx.hir_parent_iter(tcx.local_def_id_to_hir_id(owner));
    for (_, node) in around {
        match node {
            Node::Block(block) => {
                let items = block.stmts.iter().filter_map(|stmt| match stmt.kind {
                    StmtKind::Item(item) => Some(item),
                    _ => None,
                });
                let names = names_of_items(tcx, items);
                let mut written = names.written.iter().filter(|(other, ..)| *other == name);
                if let Some(&(_, did, _)) = written.next() {
                    return did == item || written.any(|&(_, did, _)| did == item);
                }
                let searched = &mut Vec::new();
                if name_by_glob(tcx, item, Some(name), &names, from, searched).is_some() {
                    return true;
                }
            }
            Node::Item(item) if matches!(item.kind, ItemKind::Mod(..)) => break,
            _ => {}
        }
    }
    search(tcx, item, Some(name), module, from, &mut Vec::new()).is_some()
}

/// Whether `name` stands for a type, a trait, or a module in `module`, whatever it is: by a
/// declaration there, by a `use`, or by a glob that brings the name in.
///
/// A name of the prelude does not count, since a `use` of another item takes its place. Neither
/// does one that only the body of a function has, nor a macro's, which has a name of its own kind.
pub fn is_name_taken(tcx: TyCtxt<'_>, name: Symbol, module: LocalModId) -> bool {
    gives_name(tcx, name, module, module.to_local_def_id(), &mut Vec::new())
}

/// Whether `module` gives the name `name` to a glob in the module `from`, or has it itself when the
/// two are one. `searched` holds the modules that the search went through.
fn gives_name(
    tcx: TyCtxt<'_>,
    name: Symbol,
    module: LocalModId,
    from: LocalDefId,
    searched: &mut Vec<LocalModId>,
) -> bool {
    if searched.contains(&module) {
        return false;
    }
    searched.push(module);
    let names = module_names(tcx, module);
    let visible = |by: LocalDefId| tcx.local_visibility(by).is_accessible_from(from, tcx);
    let mut written = names.written.iter();
    if written.any(|&(other, _, by)| other == name && visible(by)) {
        return true;
    }
    names.globs.iter().any(|&(target, by)| {
        visible(by)
            && match target.as_local() {
                Some(local) => {
                    gives_name(tcx, name, LocalModId::new_unchecked(local), from, searched)
                }
                None => tcx.module_children(target).iter().any(|child| {
                    child.vis.is_public()
                        && child.ident.name == name
                        && child.res.ns() == Some(Namespace::TypeNS)
                }),
            }
    })
}

/// The name by which `module` gives `item` to a glob in the module `from`, or has it itself when
/// the two are one. Only the name `wanted` counts where one is given. `searched` holds the modules
/// that the search went through, since globs can lead back to where they started.
fn search(
    tcx: TyCtxt<'_>,
    item: DefId,
    wanted: Option<Symbol>,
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
    let is_wanted =
        |name: Symbol| name != kw::Underscore && wanted.is_none_or(|wanted| wanted == name);
    if let Some(&(name, _, _)) =
        written.find(|&&(name, did, by)| did == item && is_wanted(name) && visible(by))
    {
        return Some(name);
    }
    name_by_glob(tcx, item, wanted, &names, from, searched)
}

/// The name that the globs of `names` give `item`, as [`search`] finds it.
fn name_by_glob(
    tcx: TyCtxt<'_>,
    item: DefId,
    wanted: Option<Symbol>,
    names: &ModuleNames,
    from: LocalDefId,
    searched: &mut Vec<LocalModId>,
) -> Option<Symbol> {
    names.globs.iter().find_map(|&(target, by)| {
        if !tcx.local_visibility(by).is_accessible_from(from, tcx) {
            return None;
        }
        let name = match target.as_local() {
            Some(local) => {
                let module = LocalModId::new_unchecked(local);
                search(tcx, item, wanted, module, from, searched)?
            }
            None => foreign_name(tcx, item, wanted, target)?,
        };
        let hidden = names.written.iter().any(|&(other, _, _)| other == name);
        (!hidden).then_some(name)
    })
}

/// The first name under which the module `module` of another crate makes `item` public, or `wanted`
/// alone where it is given.
fn foreign_name(
    tcx: TyCtxt<'_>,
    item: DefId,
    wanted: Option<Symbol>,
    module: DefId,
) -> Option<Symbol> {
    let mut children = tcx.module_children(module).iter();
    let found = children.find(|child| {
        child.vis.is_public()
            && child.res.opt_def_id() == Some(item)
            && child.ident.name != kw::Underscore
            && wanted.is_none_or(|wanted| wanted == child.ident.name)
    });
    Some(found?.ident.name)
}

/// What a module or a block says of the names of types in its scope, each with the item that says
/// so, whose visibility decides who sees the name.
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
    names_of_items(tcx, tcx.hir_get_module(module).0.item_ids.iter().copied())
}

/// The names that `items` write, and the modules whose names they take over, in their order.
fn names_of_items(tcx: TyCtxt<'_>, items: impl Iterator<Item = ItemId>) -> ModuleNames {
    let mut names = ModuleNames::default();
    for item_id in items {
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

/// Reads the blocks and the module around the owner, as [`is_in_scope_as`] does.
#[cgp_impl(new ReadScopesAround)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> NameScopeChecker {
    fn is_in_scope_as(&self, item: DefId, name: &str, owner: DefId) -> bool {
        let owner = owner.as_local();
        owner.is_some_and(|owner| is_in_scope_as(self.tcx(), item, Symbol::intern(name), owner))
    }
}
