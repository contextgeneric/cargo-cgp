//! The `check_components!` anchor: matching the failing entry by span.

use cargo_cgp_leaf::Resolved;
use cargo_cgp_rustc_check_impls::{can_use_component_supertrait, check_impls_at};
use cargo_cgp_rustc_components::marker_to_consumer;
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::Span;

use crate::resolve::anchor::consumer_obligation;
use crate::resolve::anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, HasAnchorRule,
    unmet_obligation,
};
use crate::resolve::walk::ResolveLeaves;

/// The `check_components!` anchor: resolves the root cause(s) of the check failure whose entry the
/// caret is on. `None` when no entry is there, or when the walk finds no cause behind it.
///
/// The check impl's supertrait is the user's own `CanUseComponent<Marker, Params>` assertion, which
/// this reads to learn *which* component the entry checks, but it then walks the real consumer
/// obligation `Ctx: ConsumerTrait<Params…>` that marker stands for, never the `CanUseComponent` /
/// `IsProviderFor` scaffolding, so the resolution does not depend on `IsProviderFor`.
#[cgp_impl(new CheckEntry)]
#[uses(HasTcx<'tcx>, ResolveLeaves<'tcx>)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        let tcx = self.tcx();
        // The entry the error is about is the check impl whose `Self` type carries the caret's
        // span.
        for check in check_impls_at(tcx, input.primary_span, can_use_component_supertrait) {
            let Some(can_use) = check.asserted.as_trait_clause() else {
                continue;
            };
            let Some(top) = can_use_to_consumer_obligation(tcx, can_use) else {
                continue;
            };
            if let Some(resolved) = self.resolve_leaves(top) {
                return Some(resolved);
            }
        }
        None
    }
}

impl HasAnchorRule for CheckEntry {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::CheckEntry,
        gate: unmet_obligation,
        at_call: false,
    };
}

/// The consumer obligation the `check_components!` entry whose caret sits at `primary_span`
/// asserts, read as [`CheckEntry`] reads it, from the first check impl there. `None` when no check
/// impl is there, or when its component has no consumer trait that its parameters fit.
pub fn check_entry_obligation<'tcx>(
    tcx: TyCtxt<'tcx>,
    primary_span: Span,
) -> Option<ty::PolyTraitClause<'tcx>> {
    let check = check_impls_at(tcx, primary_span, can_use_component_supertrait).next()?;
    can_use_to_consumer_obligation(tcx, check.asserted.as_trait_clause()?)
}

/// Turn a `Ctx: CanUseComponent<Marker, Params>` assertion into the real consumer obligation
/// `Ctx: ConsumerTrait<Params…>` it stands for: the marker is mapped to its consumer trait
/// (`IsProviderFor`-free, via [`marker_to_consumer`]) and the `Params` slot is ungrouped back into
/// the consumer's own arguments. The check and use-site anchors can then feed the walk a real
/// consumer obligation instead of the `CanUseComponent` wrapper. `None` when the marker keys no
/// known consumer trait, or the slot does not match the consumer's parameters.
fn can_use_to_consumer_obligation<'tcx>(
    tcx: TyCtxt<'tcx>,
    can_use: ty::PolyTraitClause<'tcx>,
) -> Option<ty::PolyTraitClause<'tcx>> {
    let trait_ref = can_use.skip_binder().trait_ref;
    // `CanUseComponent<Marker, Params>`: args are `[Ctx, Marker, Params]`.
    let context = trait_ref.self_ty();
    let marker = trait_ref.args.type_at(1);
    let params = trait_ref.args.type_at(2);
    let (consumer_did, _) = marker_to_consumer(tcx, marker)?;
    consumer_obligation(tcx, context, consumer_did, params)
}
