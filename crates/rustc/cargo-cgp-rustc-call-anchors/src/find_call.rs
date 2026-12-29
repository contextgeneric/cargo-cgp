//! The consumer traits that a failing method call could resolve through.

use cargo_cgp_leaf::Resolved;
use cargo_cgp_rustc_anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, HasAnchorRule,
    unmet_obligation,
};
use cargo_cgp_rustc_call_seeds::{CallForm, receiver_context, seed_from_call};
use cargo_cgp_rustc_dispatch_walks::is_auto_dispatch_trait;
use cargo_cgp_rustc_fields::deref_target;
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_method_calls::method_calls_at;
use cargo_cgp_rustc_method_traits::{is_trait_in_scope, traits_meant_among};
use cargo_cgp_rustc_solver::holds;
use cargo_cgp_rustc_walk::{ResolveLeaves, class_for};
use cargo_cgp_rustc_wired_types::{carries_wiring, is_context_adt};
use cgp::prelude::*;
use rustc_errors::codes::E0599;
use rustc_hir::HirId;
use rustc_middle::ty::{Ty, TyCtxt, TypeVisitableExt as _};
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::UnboundedReceiver;

/// The call-site anchor: resolves a use-site failure by re-reading the failing *call expression*
/// through a CGP consumer trait or a blanket trait, whose class [`class_for`] gives. A receiver
/// typed by a type parameter fails for the bound that its item lacks, as [`UnboundedReceiver`]
/// says. Of several traits with the method, [`traits_meant`] chooses, and the anchor declines where
/// none of its traits gives a cause. A trait that it leaves out is not tried.
///
/// `None` when no method call sits at the primary spans, the receiver's type is not syntactically
/// recoverable, or is no context without type parameters, the obligation of each trait holds, or no
/// placeholder-free root cause is found. The tool tries it after the check,
/// impl, and wrapper anchors, and before the use-site ones.
///
/// [`traits_meant`]: cargo_cgp_rustc_method_traits::traits_meant
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/call-site.md`.
#[cgp_impl(new CallSite)]
#[uses(HasTcx<'tcx>, ResolveCallSiteThrough<'tcx>)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        let tcx = self.tcx();
        self.resolve_call_site_through(input.primary_spans, |call, _, trait_did| {
            is_trait_in_scope(tcx, call, trait_did)
        })
    }
}

impl HasAnchorRule for CallSite {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::CallSite,
        gate: unmet_obligation,
        at_call: true,
    };
}

/// The dispatch-call anchor: [`CallSite`] for the "no method named" `E0599`, which rustc gives
/// where no impl of a trait in scope gives the receiver the method. On a context, it takes two
/// kinds of trait:
///
/// - a `#[cgp_auto_dispatch]` trait, whose blanket impl fails on the enum's own bounds, such as a
///   missing data derive; and
/// - a consumer trait or a blanket trait that is in scope at the call. rustc finds no method where
///   the provider trait is not imported beside the consumer trait, and where the impl of a
///   `#[cgp_fn]` fails for a field that the context lacks.
///
/// A trait of the second kind that is not in scope is left out, since the call cannot mean it, and
/// rustc's own error is right. So is one on a receiver that wires nothing and dereferences to a
/// context, whose own trait the call means. A receiver typed by a type parameter is read as
/// [`CallSite`] reads it, through a consumer trait in scope.
#[cgp_impl(new DispatchCall)]
#[uses(HasTcx<'tcx>, ResolveCallSiteThrough<'tcx>)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        let tcx = self.tcx();
        self.resolve_call_site_through(input.primary_spans, |call, receiver, trait_did| {
            is_auto_dispatch_trait(tcx, trait_did)
                || is_trait_in_scope(tcx, call, trait_did) && !leads_to_context(tcx, receiver)
        })
    }
}

impl HasAnchorRule for DispatchCall {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::DispatchCall,
        gate: |input| input.data_call_only && input.code == Some(E0599),
        at_call: true,
    };
}

/// What [`CallSite`] resolves, through the traits that the call means among those that `admits`
/// accepts for the method call and the type of its receiver that it is given. A receiver typed by
/// a type parameter does not ask `admits`.
#[cgp_fn]
#[uses(HasTcx<'tcx>, ResolveLeaves<'tcx>, UnboundedReceiver<'tcx>)]
fn resolve_call_site_through<'tcx>(
    &self,
    spans: &[Span],
    admits: impl Fn(HirId, Ty<'tcx>, DefId) -> bool,
) -> Option<Resolved> {
    let tcx = self.tcx();
    for call in method_calls_at(tcx, spans) {
        let Some(context) = receiver_context(tcx, call.receiver) else {
            // A receiver typed by a type parameter of the enclosing item is no context, but a
            // consumer method called on it fails for a bound the item does not declare.
            if let Some(resolved) = self.unbounded_receiver(&call) {
                return Some(resolved);
            }
            continue;
        };
        // Only a monomorphic context ADT can be re-checked: a type with no wiring of its own is no
        // context, and the missing typeck results would have supplied a generic one's arguments.
        if !is_context_adt(tcx, context) || context.has_param() {
            continue;
        }
        let admits = |trait_did| admits(call.hir_id, context, trait_did);
        for (trait_did, method_did, _) in traits_meant_among(tcx, &call, context, admits) {
            let Some(top) = seed_from_call(
                tcx,
                context,
                trait_did,
                method_did,
                call.args,
                CallForm::Method,
            ) else {
                continue;
            };
            if holds(tcx, top) {
                continue;
            }
            if let Some(mut resolved) = self.resolve_leaves(top) {
                // A `#[cgp_fn]` / `#[blanket_trait]` blanket trait is consumed like a consumer
                // trait but is not a CGP *component*, so it heads the diagnostic as `[CGP-E003] the
                // trait …`, or as `[CGP-E051]` when it is a builder step. [`class_for`] decides the
                // class.
                class_for(tcx, top).apply(&mut resolved);
                return Some(resolved);
            }
        }
    }
    None
}

/// How many `Deref` targets [`leads_to_context`] follows, so that types that dereference to each
/// other end the search.
const MAX_DEREFS: usize = 8;

/// Whether `ty` carries no wiring and dereferences to a type that does, as a guard or a handle of a
/// context does. A method of a component that is called on `ty` then means the context's.
///
/// A generic impl of `Deref` is not read, as [`deref_target`] says.
fn leads_to_context<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> bool {
    !carries_wiring(tcx, ty)
        && std::iter::successors(deref_target(tcx, ty), |&ty| deref_target(tcx, ty))
            .take(MAX_DEREFS)
            .any(|target| carries_wiring(tcx, target))
}
