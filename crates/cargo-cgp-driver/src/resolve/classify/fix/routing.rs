//! What the decision on the statement that a table's wiring lacks asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DEFAULT_NAMESPACE_TRAIT};
use cargo_cgp_rustc_handle::{HasTcx, find_cgp_trait, is_cgp_item};
use cargo_cgp_rustc_keys::{bounding_trait_ref, redirect_path};
use cargo_cgp_rustc_wiring_entries::impl_delegate_type;
use cargo_cgp_wiring::{
    NamespaceJoinReader, NamespaceJoinReaderComponent, RegisteredPathFinder,
    RegisteredPathFinderComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

/// Reads the namespace off the bound on the impl's key.
#[cgp_impl(new ReadBoundOfJoin)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> NamespaceJoinReader {
    fn joined_namespace(&self, join_did: DefId, join_key: Ty) -> Option<DefId> {
        // A `namespace` join bounds its key by the namespace over the context alone, while a loop
        // over `DefaultImpls1<Component>` bounds it by a table with an argument of its own.
        let bound = bounding_trait_ref(self.tcx(), join_did, join_key)?;
        (bound.args.len() == 2).then_some(bound.def_id)
    }

    fn is_default_namespace(&self, namespace: DefId) -> bool {
        is_cgp_item(
            self.tcx(),
            namespace,
            DEFAULT_NAMESPACE_TRAIT,
            CGP_COMPONENT_CRATE,
        )
    }
}

/// Finds the component's registration among the impls of `DefaultNamespace`.
#[cgp_impl(new SearchRegistrations)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> RegisteredPathFinder {
    fn registered_path(&self, key: Ty) -> Option<String> {
        registered_path(self.tcx(), key)
    }
}

/// The path `marker` registers in `DefaultNamespace` through `#[prefix]`, read from the
/// `RedirectLookup` its registration impl names, e.g. `@cgp.core.log.filter.LogFilterComponent`.
/// `None` for a component that registers none.
fn registered_path<'tcx>(tcx: TyCtxt<'tcx>, marker: Ty<'tcx>) -> Option<String> {
    let marker_def = marker.ty_adt_def()?;
    let namespace = find_cgp_trait(tcx, DEFAULT_NAMESPACE_TRAIT, CGP_COMPONENT_CRATE)?;
    tcx.all_impls(namespace).find_map(|impl_did| {
        let self_def = tcx
            .impl_trait_ref(impl_did)
            .skip_binder()
            .self_ty()
            .ty_adt_def()?;
        if self_def.did() != marker_def.did() {
            return None;
        }
        redirect_path(tcx, impl_delegate_type(tcx, impl_did)?)
    })
}
