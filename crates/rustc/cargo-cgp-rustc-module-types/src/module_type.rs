//! Reading the types of a `#[cgp_module]` from the compiler.

use cargo_cgp_facts::HasDefIdType;
use cargo_cgp_item_names::{CGP_MODULE_MACRO, INNER_MODULE_ENDING};
use cargo_cgp_module_types::{
    ModuleAlias, ModuleAliasReader, ModuleAliasReaderComponent, ModuleType, ModuleTypeLister,
    ModuleTypeListerComponent,
};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_macro_impls::is_from_macro_of_cgp;
use cgp::prelude::*;
use rustc_hir::def::DefKind;
use rustc_middle::ty::{GenericParamDefKind, TyCtxt};
use rustc_span::def_id::{DefId, LocalModId};

/// Whether `#[cgp_module]` wrote `item`, the trait of a module or the alias of one of its types.
/// The macro keeps the program's own tokens for an inner item, so that one does not count.
fn is_written_by_cgp_module(tcx: TyCtxt<'_>, item: DefId) -> bool {
    is_from_macro_of_cgp(tcx, tcx.def_span(item), |name| name == CGP_MODULE_MACRO)
}

/// The item of a kind in `kinds` that `module` declares under `name`.
fn item_in(tcx: TyCtxt<'_>, module: DefId, kinds: &[DefKind], name: &str) -> Option<DefId> {
    let is_named =
        |&item: &DefId| kinds.contains(&tcx.def_kind(item)) && tcx.item_name(item).as_str() == name;
    match module.as_local() {
        Some(local) => tcx
            .hir_get_module(LocalModId::new_unchecked(local))
            .0
            .item_ids
            .iter()
            .map(|item| item.owner_id.to_def_id())
            .find(is_named),
        None => tcx
            .module_children(module)
            .iter()
            .filter_map(|child| child.res.opt_def_id())
            .filter(|&item| tcx.opt_parent(item) == Some(module))
            .find(is_named),
    }
}

/// Lists the types from the traits that the macro wrote. Each associated type of such a trait is a
/// type of its module, and the inner item of that name stands in the module inside it.
#[cgp_impl(new ScanModuleTraits)]
#[uses(HasTcx<'tcx>)]
impl<'tcx> ModuleTypeLister {
    fn module_types(&self) -> Vec<ModuleType> {
        let tcx = self.tcx();
        let of_module = |&trait_did: &DefId| is_written_by_cgp_module(tcx, trait_did);
        let mut types = Vec::new();
        for trait_did in tcx.all_traits_including_private().filter(of_module) {
            let module = tcx.parent(trait_did);
            let module_name = tcx.item_name(module).to_string();
            let inner_name = format!("{module_name}{INNER_MODULE_ENDING}");
            // A module whose types all stand without parameters has no inner one.
            let Some(inner_module) = item_in(tcx, module, &[DefKind::Mod], &inner_name) else {
                continue;
            };
            let items = tcx.associated_items(trait_did).in_definition_order();
            // The type that a function's `impl Trait` stands for is an associated type without a
            // name.
            for name in items
                .filter(|item| item.is_type())
                .filter_map(|item| item.opt_name())
            {
                let kinds = [DefKind::Struct, DefKind::Enum];
                if let Some(item) = item_in(tcx, inner_module, &kinds, name.as_str()) {
                    types.push(ModuleType {
                        name: name.to_string(),
                        module_name: module_name.clone(),
                        trait_path: tcx.def_path_str(trait_did),
                        inner_path: tcx.def_path_str(item),
                    });
                }
            }
        }
        types
    }
}

/// Recognizes the alias by the macro that wrote it. Its first type parameter is the context.
#[cgp_impl(new ReadAliasOfModule)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ModuleAliasReader {
    fn module_alias(&self, item: DefId) -> Option<ModuleAlias> {
        let tcx = self.tcx();
        if tcx.def_kind(item) != DefKind::TyAlias || !is_written_by_cgp_module(tcx, item) {
            return None;
        }
        let params = &tcx.generics_of(item).own_params;
        let is_argument =
            |kind: &GenericParamDefKind| !matches!(kind, GenericParamDefKind::Lifetime);
        let arguments = params
            .iter()
            .filter(|param| is_argument(&param.kind))
            .count();
        Some(ModuleAlias {
            name: tcx.item_name(item).to_string(),
            params_after_context: arguments.checked_sub(1)?,
        })
    }
}
