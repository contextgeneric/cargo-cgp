//! Reading the types of a `#[cgp_module]` from the compiler.

use cargo_cgp_facts::HasDefIdType;
use cargo_cgp_item_names::{CGP_MODULE_MACRO, MODULE_TYPE_HIDDEN_PREFIX};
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
/// The macro keeps the program's own tokens for a hidden item, so that one does not count.
fn is_written_by_cgp_module(tcx: TyCtxt<'_>, item: DefId) -> bool {
    is_from_macro_of_cgp(tcx, tcx.def_span(item), |name| name == CGP_MODULE_MACRO)
}

/// The struct or enum that `module` declares under `name`.
fn data_type_in(tcx: TyCtxt<'_>, module: DefId, name: &str) -> Option<DefId> {
    let is_named = |&item: &DefId| {
        matches!(tcx.def_kind(item), DefKind::Struct | DefKind::Enum)
            && tcx.item_name(item).as_str() == name
    };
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
/// type of its module, and the hidden item stands in the module too, under the name with the
/// macro's prefix.
#[cgp_impl(new ScanModuleTraits)]
#[uses(HasTcx<'tcx>)]
impl<'tcx> ModuleTypeLister {
    fn module_types(&self) -> Vec<ModuleType> {
        let tcx = self.tcx();
        let of_module = |&trait_did: &DefId| is_written_by_cgp_module(tcx, trait_did);
        let mut types = Vec::new();
        for trait_did in tcx.all_traits_including_private().filter(of_module) {
            let items = tcx.associated_items(trait_did).in_definition_order();
            // The type that a function's `impl Trait` stands for is an associated type without a
            // name.
            for name in items
                .filter(|item| item.is_type())
                .filter_map(|item| item.opt_name())
            {
                let hidden = format!("{MODULE_TYPE_HIDDEN_PREFIX}{name}");
                if let Some(hidden) = data_type_in(tcx, tcx.parent(trait_did), &hidden) {
                    types.push(ModuleType {
                        name: name.to_string(),
                        module_name: tcx.item_name(tcx.parent(trait_did)).to_string(),
                        trait_path: tcx.def_path_str(trait_did),
                        hidden_path: tcx.def_path_str(hidden),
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
