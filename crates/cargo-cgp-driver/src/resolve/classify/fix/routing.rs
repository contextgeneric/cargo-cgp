//! Reading the routes a context's wiring takes to a component it does not wire.

use cargo_cgp_error_processing::{
    JoinedNamespace, RoutingFacts, RoutingHint, is_under_path, routing_hint,
};
use cargo_cgp_item_names::{
    CGP_COMPONENT_CRATE, DEFAULT_NAMESPACE_TRAIT, DELEGATE_ASSOC, DELEGATE_COMPONENT_TRAIT,
};
use cargo_cgp_wiring_key::WiringKey;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::def_id::DefId;

use crate::resolve::query::{
    bounding_trait_ref, describe_key, find_cgp_trait, is_cgp_item, namespace_delegate,
    redirect_path,
};

/// The namespace join, the inheritance, or the `open` statement that `context`'s wiring lacks for
/// `marker`, a component it does not wire, when no lookup reaches the entries the context wires for
/// it. [`routing_hint`] decides it over the facts read here: the context's path entries, the
/// namespace it joins, and the path the component registers in `DefaultNamespace`.
pub fn missing_route<'tcx>(
    tcx: TyCtxt<'tcx>,
    context: Ty<'tcx>,
    marker: Ty<'tcx>,
) -> Option<RoutingHint> {
    let (ty::Adt(context_def, _), ty::Adt(marker_def, _)) = (context.kind(), marker.kind()) else {
        return None;
    };
    let delegate_component = find_cgp_trait(tcx, DELEGATE_COMPONENT_TRAIT, CGP_COMPONENT_CRATE)?;
    let mut paths = Vec::new();
    let mut joined = JoinedNamespace::Nothing;
    for impl_did in tcx.all_impls(delegate_component) {
        let trait_ref = tcx
            .impl_trait_ref(impl_did)
            .instantiate_identity()
            .skip_norm_wip();
        match trait_ref.self_ty().kind() {
            ty::Adt(def, _) if def.did() == context_def.did() => {}
            _ => continue,
        }
        let key = trait_ref.args.type_at(1);
        match describe_key(tcx, key, impl_did) {
            Some(WiringKey::Path(path)) => paths.push(path),
            // A `namespace` join bounds its key by the namespace over the context alone. A
            // bare-key `for` loop over a namespace's table writes the same impl, so it reads as a
            // join, while one over a table with arguments of its own, such as
            // `DefaultImpls1<Component>`, does not.
            Some(WiringKey::Blanket(namespace)) => {
                let is_join = bounding_trait_ref(tcx, impl_did, key)
                    .is_some_and(|bound| bound.args.len() == 2);
                joined = if is_join {
                    joined_namespace(tcx, impl_did, key, marker, namespace)
                } else {
                    JoinedNamespace::OtherBlanket
                };
            }
            _ => {}
        }
    }
    let marker_path = format!("@{}", tcx.item_name(marker_def.did()));
    let registered = registered_path(tcx, marker);
    routing_hint(RoutingFacts {
        under_registered_path: registered
            .is_some_and(|registered| paths.iter().any(|path| is_under_path(path, &registered))),
        joined,
        under_marker: paths.iter().any(|path| is_under_path(path, &marker_path)),
    })
}

/// What the context's namespace join, the blanket impl `join_did` over its key parameter
/// `join_key`, means for `marker`: a namespace that routes it, or one that does not.
fn joined_namespace<'tcx>(
    tcx: TyCtxt<'tcx>,
    join_did: DefId,
    join_key: Ty<'tcx>,
    marker: Ty<'tcx>,
    namespace: String,
) -> JoinedNamespace {
    let routes_directly = bounding_trait_ref(tcx, join_did, join_key).is_some_and(|bound| {
        is_cgp_item(
            tcx,
            bound.def_id,
            DEFAULT_NAMESPACE_TRAIT,
            CGP_COMPONENT_CRATE,
        )
    });
    if routes_directly || namespace_delegate(tcx, join_did, join_key, marker).is_some() {
        JoinedNamespace::Routing
    } else {
        JoinedNamespace::NotRouting(namespace)
    }
}

/// The path `marker` registers in `DefaultNamespace` through `#[prefix]`, read from the
/// `RedirectLookup` its registration impl names, e.g. `@cgp.core.log.filter.LogFilterComponent`.
/// `None` for a component that registers none.
fn registered_path<'tcx>(tcx: TyCtxt<'tcx>, marker: Ty<'tcx>) -> Option<String> {
    let ty::Adt(marker_def, _) = marker.kind() else {
        return None;
    };
    let namespace = find_cgp_trait(tcx, DEFAULT_NAMESPACE_TRAIT, CGP_COMPONENT_CRATE)?;
    tcx.all_impls(namespace).find_map(|impl_did| {
        let ty::Adt(self_def, _) = tcx.impl_trait_ref(impl_did).skip_binder().self_ty().kind()
        else {
            return None;
        };
        if self_def.did() != marker_def.did() {
            return None;
        }
        let delegate = tcx
            .associated_items(impl_did)
            .in_definition_order()
            .find(|item| item.name().as_str() == DELEGATE_ASSOC)?;
        let delegate = tcx
            .type_of(delegate.def_id)
            .instantiate_identity()
            .skip_norm_wip();
        redirect_path(tcx, delegate)
    })
}
