//! The `#[check_providers]` anchor: matching the failing provider entry by span.

use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, IS_PROVIDER_FOR_TRAIT};
use cargo_cgp_leaf::Resolved;
use cargo_cgp_rustc_anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, HasAnchorRule,
    unmet_obligation,
};
use cargo_cgp_rustc_check_impls::check_impls_at;
use cargo_cgp_rustc_components::marker_to_consumer;
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cargo_cgp_rustc_walk::ResolveProviderLeaves;
use cargo_cgp_signals::names_component;
use cgp::prelude::*;
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::def_id::DefId;

use crate::resolve::anchor::provider_obligation;

/// The `#[check_providers]` anchor: resolves the root cause(s) of the entry that the caret is on,
/// or `None` if no such entry is there, or if the walk finds no cause behind any.
///
/// One caret can carry several entries: `check_components!` re-spans every entry onto the token the
/// attribute names, so a table listing two components under one `#[check_providers(P)]` puts both
/// entries' check impls at the same primary span. Each failing entry gets its own `E0277`, whose
/// message names that entry's component (`… IsProviderFor<FarewellComponent, App> …`), and the
/// impls otherwise differ only in their spans' syntax contexts, an expansion detail the compiler is
/// free to reuse. The message therefore picks the entry the diagnostic is about, and the first
/// entry that resolves stands in when the message names none, which is a caret with one entry.
///
/// `check_components!` lowers a `#[check_providers(P)]` entry to an impl of a generated check trait
/// whose supertrait is `IsProviderFor<Component, Context, Params>`, with the listed provider as
/// `Self` and its span on the entry the user wrote. The anchor reads that assertion only to learn
/// which provider, component, and context the entry names, then walks the real provider obligation
/// `P: ProviderTrait<Context, Params…>`, so the tree starts at the provider the entry lists rather
/// than at the context's own wiring, which may not wire that provider at all.
#[cgp_impl(new ProviderCheck)]
#[uses(HasTcx<'tcx>, ResolveProviderLeaves<'tcx>)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        let tcx = self.tcx();
        let mut first_resolved = None;
        for check in check_impls_at(tcx, input.primary_span, provider_check_supertrait) {
            let Some(is_provider_for) = check.asserted.as_trait_clause() else {
                continue;
            };
            let is_provider_for = is_provider_for.skip_binder().trait_ref;
            // `IsProviderFor<Component, Context, Params>` on the provider: args are
            // `[Provider, Component, Context, Params]`.
            let provider = is_provider_for.self_ty();
            let marker = is_provider_for.args.type_at(1);
            let context = is_provider_for.args.type_at(2);
            let params = is_provider_for.args.type_at(3);
            let Some((consumer_did, provider_did)) = marker_to_consumer(tcx, marker) else {
                continue;
            };
            let Some(top) =
                provider_obligation(tcx, provider, provider_did, context, consumer_did, params)
            else {
                continue;
            };
            let Some(resolved) = self.resolve_provider_leaves(top, context) else {
                continue;
            };
            if let Some(message) = input.message
                && marker_path(tcx, marker).is_some_and(|path| names_component(message, &path))
            {
                return Some(resolved);
            }
            first_resolved.get_or_insert(resolved);
        }
        first_resolved
    }
}

impl HasAnchorRule for ProviderCheck {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::ProviderCheck,
        gate: unmet_obligation,
        at_call: false,
    };
}

/// The path that rustc gives the component marker `marker`, or `None` for a type that
/// is no struct, enum, or union.
fn marker_path(tcx: TyCtxt<'_>, marker: ty::Ty<'_>) -> Option<String> {
    marker.ty_adt_def().map(|def| tcx.def_path_str(def.did()))
}

/// The `IsProviderFor<..>` supertrait clause of `trait_did` when it is a provider check trait: one
/// generic over the component it checks, as `#[check_providers]` generates. A component's own
/// provider trait also carries `IsProviderFor` as a supertrait, but keyed on its own marker, so it
/// never matches. Anchored by `DefId` to `cgp_component`.
fn provider_check_supertrait(tcx: TyCtxt<'_>, trait_did: DefId) -> Option<ty::Clause<'_>> {
    for &(clause, _) in tcx.explicit_super_clauses_of(trait_did).skip_binder() {
        if let Some(tp) = clause.as_trait_clause()
            && is_cgp_item(tcx, tp.def_id(), IS_PROVIDER_FOR_TRAIT, CGP_COMPONENT_CRATE)
            && matches!(
                tp.skip_binder().trait_ref.args.type_at(1).kind(),
                ty::Param(_)
            )
        {
            return Some(clause);
        }
    }
    None
}
