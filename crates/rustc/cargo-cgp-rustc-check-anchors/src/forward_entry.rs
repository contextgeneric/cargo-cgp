//! The forwarding-entry anchor: a `Key -> Table` wiring entry whose table lacks the key.

use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DELEGATE_COMPONENT_TRAIT};
use cargo_cgp_leaf::Resolved;
use cargo_cgp_rustc_anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, HasAnchorRule,
    trait_bound,
};
use cargo_cgp_rustc_components::{component_params, marker_to_consumer};
use cargo_cgp_rustc_handle::{HasTcx, byte_range, is_cgp_item};
use cargo_cgp_rustc_seeds::consumer_obligation;
use cargo_cgp_rustc_solver::holds;
use cargo_cgp_rustc_walk::ResolveLeaves;
use cargo_cgp_rustc_wiring_entries::local_wiring_entries;
use cgp::prelude::*;
use rustc_middle::ty::TypeVisitableExt as _;

/// The forwarding-entry anchor: resolves an error the compiler raises on a `Key -> Table` entry of
/// `delegate_components!`. The entry lowers to
/// `impl DelegateComponent<Key> for Context where Table: DelegateComponent<Key>`, with the bound
/// spanned onto the entry's `->`. When the table lacks the key, the compiler reports the unprovable
/// bound under the entry's `-> Table` caret (and the `Delegate` projection it leaves unsized),
/// before any check or call that uses the entry. The entry wires `Key` on the context, so its
/// failure is the consumer obligation that wiring serves, seeded and walked as a check of the
/// component would be; the cause and the chain are then the check's, and a later report of the same
/// failure de-duplicates against this one.
///
/// `None` when no local entry's forwarding bound on another table sits at the caret, when the
/// context or the key holds a type parameter, when the key is not a bare component marker without
/// parameters (its consumer obligation needs values the entry does not name), or when the consumer
/// obligation holds or walks to no cause.
#[cgp_impl(new ForwardingEntry)]
#[uses(HasTcx<'tcx>, ResolveLeaves<'tcx>)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        let tcx = self.tcx();
        for entry in local_wiring_entries(tcx) {
            let (context, key) = (entry.table, entry.key);
            let bounds = tcx.clauses_of(entry.impl_did).clauses;
            let forwards_at_caret = bounds.iter().any(|&(clause, span)| {
                let Some(bound) = clause.as_trait_clause() else {
                    return false;
                };
                let bound = bound.skip_binder().trait_ref;
                is_cgp_item(
                    tcx,
                    bound.def_id,
                    DELEGATE_COMPONENT_TRAIT,
                    CGP_COMPONENT_CRATE,
                ) && bound.args.type_at(1) == key
                    && bound.self_ty() != context
                    && input
                        .primary_spans
                        .iter()
                        .any(|&caret| byte_range(caret).contains(byte_range(span)))
            });
            if !forwards_at_caret {
                continue;
            }
            if context.has_param() || key.has_param() || !component_params(tcx, key).is_empty() {
                return None;
            }
            let (consumer_did, _) = marker_to_consumer(tcx, key)?;
            let top = consumer_obligation(tcx, context, consumer_did, tcx.types.unit)?;
            if holds(tcx, top) {
                return None;
            }
            return self.resolve_leaves(top);
        }
        None
    }
}

impl HasAnchorRule for ForwardingEntry {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::ForwardingEntry,
        gate: trait_bound,
        at_call: true,
    };
}
