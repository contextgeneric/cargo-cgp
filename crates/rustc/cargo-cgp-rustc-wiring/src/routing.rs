//! What the decision on the statement that a table's wiring lacks asks of the compiler.

use cargo_cgp_facts::HasTyType;
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DEFAULT_NAMESPACE_TRAIT};
use cargo_cgp_rustc_handle::{HasTcx, find_cgp_trait};
use cargo_cgp_rustc_keys::redirect_path;
use cargo_cgp_rustc_wiring_entries::impl_delegate_type;
use cargo_cgp_wiring::{RegisteredPathFinder, RegisteredPathFinderComponent};
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

/// Finds the component's registration among the impls of `DefaultNamespace`.
#[cgp_impl(new SearchRegistrations)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> RegisteredPathFinder {
    fn registered_path(&self, key: Ty) -> Option<String> {
        registered_path(self.tcx(), key)
    }

    fn is_registered(&self, key: Ty) -> bool {
        registrations(self.tcx(), key).next().is_some()
    }
}

/// The impls of `DefaultNamespace` for the component whose key is `marker`, whatever arguments the
/// key has. Each one is an entry of the namespace, which redirects to a path or names a default
/// provider. A type that no crate declares, such as a primitive, has none.
fn registrations<'tcx>(tcx: TyCtxt<'tcx>, marker: Ty<'tcx>) -> impl Iterator<Item = DefId> {
    let marker_def = marker.ty_adt_def().map(|def| def.did());
    let namespace = find_cgp_trait(tcx, DEFAULT_NAMESPACE_TRAIT, CGP_COMPONENT_CRATE);
    let impls = namespace.into_iter().flat_map(move |ns| tcx.all_impls(ns));
    impls.filter(move |&impl_did| {
        let self_ty = tcx.impl_trait_ref(impl_did).skip_binder().self_ty();
        let self_def = self_ty.ty_adt_def().map(|def| def.did());
        self_def.is_some() && self_def == marker_def
    })
}

/// The path `marker` registers in `DefaultNamespace` through `#[prefix]`, read from the
/// `RedirectLookup` its registration impl names, e.g. `@cgp.core.log.filter.LogFilterComponent`.
/// `None` for a component that registers none.
fn registered_path<'tcx>(tcx: TyCtxt<'tcx>, marker: Ty<'tcx>) -> Option<String> {
    registrations(tcx, marker)
        .find_map(|impl_did| redirect_path(tcx, impl_delegate_type(tcx, impl_did)?))
}
