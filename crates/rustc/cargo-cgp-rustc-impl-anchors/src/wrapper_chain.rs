//! The foreign-wrapper anchor: descending a `where`-clause chain to a CGP consumer.

use cargo_cgp_cause::{
    CanMergeCauses, Causes, ChainNode, DepNode, HasChainTypes, HasLeafType, Subject,
};
use cargo_cgp_leaf::{ConsumerFailure, Leaf, RealLeaf, Resolved, ResolvedClass, WrapperFailure};
use cargo_cgp_rustc_anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, HasAnchorRule,
    unmet_obligation,
};
use cargo_cgp_rustc_components::{consumer_provider_trait, is_provider_trait};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_solver::{holds, match_impl};
use cargo_cgp_rustc_walk::ResolveLeaves;
use cargo_cgp_rustc_wired_types::{carries_wiring, is_context_adt};
use cgp::prelude::*;
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::print::PrintTraitRefExt as _;
use rustc_middle::ty::{self, TyCtxt, TypeVisitableExt as _, TypingMode, Upcast as _};
use rustc_trait_selection::traits::ObligationCtxt;

use crate::enclosing_impls::{enclosing_trait_impls, is_about_impl};

/// The foreign-wrapper anchor: resolves the root cause(s) of a CGP wiring failure reported inside a
/// hand-written impl whose `Self` is a foreign type holding the context, by descending the impl's
/// unmet supertrait through each impl's `where` clauses to a CGP consumer on a context. `None` when
/// no such chain reaches one with a cause that the walk finds. The impl of a provider is not read.
///
/// The anchor does not ask whether `Self` is foreign, and names it as a context where it carries
/// wiring. A list of anchors tries [`ImplSite`](super::ImplSite) before it, which takes an impl on
/// a context whose own supertrait is the CGP trait.
///
/// The diagnostic's primary spans are gated by `is_about_impl` as the impl-site anchor's are. See
/// `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md`.
#[cgp_impl(new WrapperChain)]
#[uses(HasTcx<'tcx>, CollectWrapperChainCauses<'tcx>, CanMergeCauses)]
#[use_type(
    HasLeafType.{Leaf = Leaf},
    HasChainTypes.{open ChainNode},
    CanMergeCauses.{open Causes},
)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        let (tcx, spans) = (self.tcx(), input.primary_spans);
        for impl_did in enclosing_trait_impls(tcx, spans) {
            let trait_ref = tcx
                .impl_trait_ref(impl_did)
                .instantiate_identity()
                .skip_norm_wip();
            // A provider-trait impl's `Self` is a provider struct, and its supertrait is
            // `IsProviderFor`, so descending it would route the cause through that workaround,
            // leaking `IsProviderFor` and the provider trait's own `__Context__` parameter into the
            // tree. A caret on a provider's own impl is a documented decline (mirrored in
            // [`ImplSite`](super::ImplSite)).
            if is_provider_trait(tcx, trait_ref.def_id) {
                continue;
            }
            if !is_about_impl(tcx, impl_did, trait_ref.def_id, spans) {
                continue;
            }
            let self_ty = tcx.erase_and_anonymize_regions(trait_ref.self_ty());
            // The case of a direct supertrait on a context is `ImplSite`'s. Here the CGP consumer
            // is reached through `where`-clause hops.
            let wrapper = trait_ref.print_only_trait_path().to_string();
            let top_node = DepNode::Trait {
                trait_ref: wrapper.clone(),
                subject: Subject::Type(self_ty.to_string()),
            };

            // Descend each unmet supertrait of the impl's own trait, collecting a cause per CGP
            // handoff reached beneath it.
            let mut found = ChainCauses::default();
            for &(clause, _) in tcx
                .explicit_super_clauses_of(trait_ref.def_id)
                .skip_binder()
            {
                let concrete = clause.instantiate_supertrait(tcx, ty::Binder::dummy(trait_ref));
                let Some(sup) = concrete.as_trait_clause() else {
                    continue;
                };
                if holds(tcx, sup) {
                    continue;
                }
                self.collect_wrapper_chain_causes(sup, &[], 0, &mut found);
            }

            if !found.causes.is_empty() {
                // Head every cause's paths with the impl's own trait (the code the programmer
                // wrote), and keep one cause per distinct leaf, since separate supertraits can
                // descend to the same one.
                let causes = self.from_sub_chains(found.causes).headed_by(&top_node);
                return Some(Resolved {
                    context: self_ty.to_string(),
                    consumers: vec![wrapper],
                    // The impl's own trait heads the header; a routing wrapper such as
                    // `CanAddApiRoutes` is a plain trait, not a CGP consumer, so it reads
                    // `the trait` (`CGP-E003`).
                    class: if consumer_provider_trait(tcx, trait_ref.def_id).is_some() {
                        ResolvedClass::Consumer(ConsumerFailure)
                    } else {
                        ResolvedClass::Wrapper(WrapperFailure)
                    },
                    // `Self` is usually a foreign wrapper holding the context, which is named
                    // plainly. An impl on a context reaches this too, when only a further impl
                    // leads to the CGP trait.
                    subject_is_context: carries_wiring(tcx, self_ty),
                    causes,
                    growing: found.growing,
                });
            }
        }
        None
    }
}

impl HasAnchorRule for WrapperChain {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::WrapperChain,
        gate: unmet_obligation,
        at_call: false,
    };
}

/// Bound on how deep the wrapper-chain descent walks before giving up. Real wrapper chains
/// (`CanAddApiRoutes → CanAddMainApiRoutes → CanAddRoute → …`) are only a few hops.
const MAX_WRAPPER_DEPTH: u32 = 32;

/// What a descent through ordinary traits has found so far.
#[derive(Default)]
struct ChainCauses {
    /// Each cause, with the chain from the first bound of the descent.
    causes: Vec<(Leaf, Vec<ChainNode<RealLeaf>>)>,
    /// The first larger requirement of the first lookup that grows among the consumers met.
    growing: Option<String>,
}

/// Descend `obligation` (an unmet ordinary-trait bound) looking for the nearest CGP consumer on a
/// context beneath it, and append a cause per one found to `out`. Such a consumer obligation
/// (`App: CanHandleApi<GreetApi>`) is the handoff: `consumer_handoff` recovers its
/// dependency tree, the descent stops there (that recovery walks the CGP chain the rest of the
/// way), and the ordinary hops that led here are prepended as `trait impl` nodes. Anything else is
/// descended through its satisfying impl's `where`-clause obligations ([`wrapper_chain_children`]),
/// following only the unmet ones.
///
/// The descent reaches the consumer two ways, both handled by `wrapper_chain_children`: as a direct
/// `where`-clause bound, or as the *base* of a projection bound
/// (`<App as CanHandleApi<GreetApi>>::Response: Send`), since a `where`-clause naming an associated
/// type of the broken consumer makes the outer trait genuinely fail (the direct
/// `App: CanHandleApiSend<GreetApi>` bound is instead *assumed to hold* off its ill-formed impl, so
/// it is never the failing route). A branch with no satisfying impl, or one reaching no consumer
/// within [`MAX_WRAPPER_DEPTH`], contributes nothing: only a genuine CGP consumer is ever reported,
/// so a wandering descent cannot fabricate a cause.
#[cgp_fn]
#[uses(HasTcx<'tcx>, ConsumerHandoff<'tcx>)]
fn collect_wrapper_chain_causes<'tcx>(
    &self,
    obligation: ty::PolyTraitClause<'tcx>,
    chain: &[DepNode],
    depth: u32,
    out: &mut ChainCauses,
) {
    let tcx = self.tcx();
    if depth > MAX_WRAPPER_DEPTH {
        return;
    }

    // The handoff: `obligation` is a CGP consumer on a context. Recover its cause tree and
    // prepend the chain of ordinary hops that led here.
    if let Some(resolved) = self.consumer_handoff(obligation) {
        // Prepend the ordinary hops that led here to each path. `WrapperChain` groups them
        // by leaf, so alternative routes reaching one cause down different branches all survive.
        for cause in resolved.causes.iter() {
            for path in &cause.paths {
                let path = prepend_chain(chain, path.clone());
                out.causes.push((cause.leaf.clone(), path));
            }
        }
        out.growing = out.growing.take().or(resolved.growing);
        return;
    }

    // Not a handoff: descend the obligations of the impl that would satisfy it: its direct trait
    // bounds and the base trait ref of each associated-type `where`-clause bound.
    let Some(children) = wrapper_chain_children(tcx, obligation) else {
        return;
    };
    let trait_ref = obligation.skip_binder().trait_ref;
    let node = DepNode::Trait {
        trait_ref: trait_ref.print_only_trait_path().to_string(),
        subject: Subject::Type(
            tcx.erase_and_anonymize_regions(trait_ref.self_ty())
                .to_string(),
        ),
    };
    let mut next_chain = chain.to_vec();
    next_chain.push(node);
    for child in children {
        if holds(tcx, child) {
            continue;
        }
        self.collect_wrapper_chain_causes(child, &next_chain, depth + 1, out);
    }
}

/// What the walk finds behind `obligation`, with a cause per root cause, when it *is* a CGP
/// consumer trait on a context (`App: CanHandleApi<GreetApi>`): the handoff the wrapper-chain
/// descent hands off to the ordinary walk. `obligation` already is the consumer obligation the walk
/// wants, with its concrete component parameters preserved, so it is walked directly, with no
/// `CanUseComponent`/`IsProviderFor` detour, and the returned trees are already headed by the
/// consumer node. `None` when `obligation`'s `Self` is not a context ADT, when its trait is not a
/// CGP consumer, or when the walk finds no cause, so the descent keeps walking rather than
/// stopping.
#[cgp_fn]
#[uses(HasTcx<'tcx>, ResolveLeaves<'tcx>)]
fn consumer_handoff<'tcx>(&self, obligation: ty::PolyTraitClause<'tcx>) -> Option<Resolved> {
    let tcx = self.tcx();
    let trait_ref = obligation.skip_binder().trait_ref;
    let context = tcx.erase_and_anonymize_regions(trait_ref.self_ty());
    if !is_context_adt(tcx, context) {
        return None;
    }
    // A CGP consumer trait pairs with a provider trait through its blanket impl; a plain trait does
    // not, so it is not a handoff.
    consumer_provider_trait(tcx, trait_ref.def_id)?;
    self.resolve_leaves(obligation)
}

/// The obligations to descend from an unmet ordinary-trait bound: the `where`-clause obligations of
/// the impl that would satisfy it, with each associated-type bound replaced by its *base* trait ref
/// (`<App as CanHandleApi<Api>>::Response: Send` → `App: CanHandleApi<Api>`). The lifetimes that
/// the bound's own `for<'a>` introduces are erased in that base.
///
/// A projection bound really rests on the base, and it is concrete even when the projected type
/// itself is not, which is exactly why the ordinary
/// [`impl_where_obligations`](cargo_cgp_rustc_solver::impl_where_obligations) (which normalizes,
/// turning the projection into an inference variable it then drops) cannot surface it. `None` when
/// no impl matches. A bound that the impl leaves with an unknown type is left out. Matches each
/// impl as `impl_where_obligations` does ([`match_impl`]), in the order the compiler lists them,
/// but reads the impl's predicates un-normalized so an associated-type `Self` survives long enough
/// to read its base.
fn wrapper_chain_children<'tcx>(
    tcx: TyCtxt<'tcx>,
    obligation: ty::PolyTraitClause<'tcx>,
) -> Option<Vec<ty::PolyTraitClause<'tcx>>> {
    for impl_did in tcx.all_impls(obligation.def_id()) {
        let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
        let ocx = ObligationCtxt::new(&infcx);
        let Some(impl_args) = match_impl(&ocx, obligation.map_bound(|p| p.trait_ref), impl_did)
        else {
            continue;
        };

        let mut children = Vec::new();
        for (predicate, _) in tcx.clauses_of(impl_did).instantiate(tcx, impl_args) {
            // Keep the predicate un-normalized so an associated-type `Self` survives;
            // `skip_norm_wip` unwraps without normalizing, unlike the `ocx.normalize` a
            // trait-clause walk uses.
            let clause = infcx.deeply_resolve_ignoring_regions(predicate.skip_norm_wip());
            let clause = tcx.erase_and_anonymize_regions(clause);
            let Some(tp) = clause.as_trait_clause() else {
                continue;
            };
            // An associated-type bound (`<App as CanHandleApi<Api>>::Response: Send`) descends to
            // the projection's base trait (`App: CanHandleApi<Api>`) (what it truly rests on)
            // rather than the bound itself. The base leaves the binder of a bound over every
            // lifetime (`for<'a> <App as CanView<'a>>::Out: Send`), so its lifetimes are erased.
            let child = match tp.self_ty().skip_binder().kind() {
                ty::Alias(_, alias) if matches!(alias.kind, ty::AliasTyKind::Projection { .. }) => {
                    let base = tp.self_ty().rebind(alias.trait_ref(tcx));
                    ty::Binder::dummy(tcx.instantiate_bound_regions_with_erased(base)).upcast(tcx)
                }
                _ => tp,
            };
            // An unconstrained impl parameter leaves inference vars behind; such a child cannot be
            // re-checked in a fresh context, so skip it.
            if child.has_non_region_infer() {
                continue;
            }
            children.push(child);
        }
        return Some(children);
    }
    None
}

/// Prepend a top-to-bottom list of ordinary-hop nodes to `path`, so `chain[0]` becomes the
/// outermost node above the recovered CGP chain.
fn prepend_chain(
    chain: &[DepNode],
    mut path: Vec<ChainNode<RealLeaf>>,
) -> Vec<ChainNode<RealLeaf>> {
    for hop in chain.iter().rev() {
        path.insert(0, ChainNode::<RealLeaf>::Hop(hop.clone()));
    }
    path
}
