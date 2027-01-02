//! The `#[check_providers]` anchor: matching the failing provider entry by span.

use cargo_cgp_leaf::Resolved;
use cargo_cgp_rustc_anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, HasAnchorRule,
    unmet_obligation,
};
use cargo_cgp_rustc_check_impls::{check_impls_at, provider_check_supertrait};
use cargo_cgp_rustc_components::marker_to_consumer;
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_seeds::provider_obligation;
use cargo_cgp_rustc_walk::ResolveProviderLeaves;
use cargo_cgp_signals::names_component;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::Span;

/// The `#[check_providers]` anchor: resolves the root cause(s) of the entry that the caret is on,
/// or `None` if no such entry is there, or if the walk finds no cause behind any.
///
/// One caret can carry several entries: `check_components!` re-spans every entry onto the token the
/// attribute names, so a table listing two components under one `#[check_providers(P)]` puts both
/// entries' check impls at the same primary span. Each failing entry gets its own `E0277`, whose
/// message names that entry's component (`… IsProviderFor<FarewellComponent, App> …`), and the
/// impls otherwise differ only in their spans' syntax contexts, an expansion detail the compiler is
/// free to reuse. The message therefore picks the entry the diagnostic is about. The first entry
/// that resolves stands in when the message names none of those that do.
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
            let Some(entry) = provider_entry(tcx, check.asserted) else {
                continue;
            };
            let Some(resolved) = self.resolve_provider_leaves(entry.obligation, entry.context)
            else {
                continue;
            };
            if let Some(message) = input.message
                && marker_path(tcx, entry.marker)
                    .is_some_and(|path| names_component(message, &path))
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

/// The obligation of the provider trait, with the context that it is for, of the
/// `#[check_providers]` entry at `primary_span` whose bound prints as `requirement`, such as
/// `GreetHello: IsProviderFor<GreeterComponent, App>`.
///
/// Every entry of one attribute is at the same place. The whole bound tells them apart, also where
/// two entries are for one component with different parameters.
///
/// Postcondition: `None` when no entry there prints so.
///
/// Precondition: the compiler has worked out the shortest paths of its types.
pub fn provider_entry_obligation<'tcx>(
    tcx: TyCtxt<'tcx>,
    primary_span: Span,
    requirement: &str,
) -> Option<(ty::PolyTraitClause<'tcx>, Ty<'tcx>)> {
    let check = check_impls_at(tcx, primary_span, provider_check_supertrait)
        .find(|check| check.asserted.to_string() == requirement)?;
    let entry = provider_entry(tcx, check.asserted)?;
    Some((entry.obligation, entry.context))
}

/// What an entry of a `#[check_providers]` attribute asserts.
struct ProviderEntry<'tcx> {
    /// `Provider: ProviderTrait<Context, Params…>`.
    obligation: ty::PolyTraitClause<'tcx>,
    context: Ty<'tcx>,
    /// The key of the component.
    marker: Ty<'tcx>,
}

/// Reads the entry off `asserted`, its `Provider: IsProviderFor<Component, Context, Params>`.
/// `None` when the key is that of no component, or when the parameters do not fit its trait.
fn provider_entry<'tcx>(
    tcx: TyCtxt<'tcx>,
    asserted: ty::Clause<'tcx>,
) -> Option<ProviderEntry<'tcx>> {
    let is_provider_for = asserted.as_trait_clause()?.skip_binder().trait_ref;
    // The args are `[Provider, Component, Context, Params]`.
    let provider = is_provider_for.self_ty();
    let marker = is_provider_for.args.type_at(1);
    let context = is_provider_for.args.type_at(2);
    let params = is_provider_for.args.type_at(3);
    let (consumer_did, provider_did) = marker_to_consumer(tcx, marker)?;
    let obligation =
        provider_obligation(tcx, provider, provider_did, context, consumer_did, params)?;
    Some(ProviderEntry {
        obligation,
        context,
        marker,
    })
}

/// The path that rustc gives the component marker `marker`, or `None` for a type that
/// is no struct, enum, or union.
fn marker_path(tcx: TyCtxt<'_>, marker: Ty<'_>) -> Option<String> {
    marker.ty_adt_def().map(|def| tcx.def_path_str(def.did()))
}
