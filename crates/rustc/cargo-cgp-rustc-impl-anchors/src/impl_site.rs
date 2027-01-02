//! The impl-site anchor: a wiring failure surfaced inside a hand-written `impl Trait for Context`.

use cargo_cgp_cause::{
    CanMergeCauses, Causes, ChainNode, DepNode, HasChainTypes, HasLeafType, Subject,
};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DELEGATE_COMPONENT_TRAIT};
use cargo_cgp_leaf::{ConsumerFailure, Leaf, RealLeaf, Resolved, ResolvedClass, WrapperFailure};
use cargo_cgp_rustc_anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, HasAnchorRule,
    unmet_obligation,
};
use cargo_cgp_rustc_blanket_traits::is_blanket_trait;
use cargo_cgp_rustc_check_impls::can_use_component_supertrait;
use cargo_cgp_rustc_components::{consumer_provider_trait, is_provider_trait};
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cargo_cgp_rustc_solver::holds;
use cargo_cgp_rustc_walk::{ResolveLeaves, class_for};
use cargo_cgp_rustc_wired_types::{carries_wiring, is_context_adt};
use cgp::prelude::*;
use rustc_middle::ty::print::PrintTraitRefExt as _;
use rustc_middle::ty::{self, TyCtxt, Upcast as _};
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::enclosing_impls::{enclosing_trait_impls, is_about_impl};

/// The impl-site anchor: resolves the root cause(s) of a CGP wiring failure reported *inside a
/// hand-written `impl` block*. A bound of the impl's own `where` clause at the caret comes first,
/// when it requires a CGP consumer trait of a context, or an entry of a context's table. Its
/// failure is that context's own. Otherwise
/// an impl on a context fails for its unmet supertraits that are CGP consumer traits or blanket
/// traits, with the tree headed by the impl's own trait. `None` when no enclosing impl has either,
/// or when the walk finds no cause behind it.
///
/// An impl counts only when one of the diagnostic's primary spans is about the impl itself
/// (`is_about_impl`). The impl that a check macro writes is not read, and of the impl of a provider
/// only the `where` clause is. See
/// `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md`.
#[cgp_impl(new ImplSite)]
#[uses(HasTcx<'tcx>, WhereBoundOnContext<'tcx>, WrapperConsumerCauses<'tcx>)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        let (tcx, spans) = (self.tcx(), input.primary_spans);
        for impl_did in enclosing_trait_impls(tcx, spans) {
            // Safe because `enclosing_trait_impls` keeps only `of_trait` impls.
            let trait_ref = tcx
                .impl_trait_ref(impl_did)
                .instantiate_identity()
                .skip_norm_wip();
            if !is_about_impl(tcx, impl_did, trait_ref.def_id, spans) {
                continue;
            }
            // A `check_components!` check impl (its trait's supertrait is `CanUseComponent`) is the
            // check anchor's to read; its generated trait is no wrapper the programmer wrote.
            if can_use_component_supertrait(tcx, trait_ref.def_id).is_some() {
                continue;
            }
            // The impl's own `where` clause can name a concrete context (`where Inner: CanCompute`
            // on a provider, `where App: CanRun` on a wrapper of a foreign type, `where Table:
            // DelegateComponent<Key>` on a hand-written entry), and the compiler reports such a
            // bound failing at the bound itself. That is a real wiring failure, so recover it as
            // the obligation it is, de-duplicating into that context's own check.
            if let Some(resolved) = self.where_bound_on_context(impl_did, spans) {
                return Some(resolved);
            }
            // A provider-trait impl (`impl Runner<Ctx> for RunViaInner`) has a *provider* struct as
            // its `Self`, not a context, and its only supertrait is `IsProviderFor`, so the
            // supertrait recovery below would reach a consumer only via the `IsProviderFor`
            // workaround this resolver sheds (leaking `IsProviderFor` and the trait's `__Context__`
            // into the tree). Skip that.
            if is_provider_trait(tcx, trait_ref.def_id) {
                continue;
            }
            let context = tcx.erase_and_anonymize_regions(trait_ref.self_ty());
            // Only a context struct/enum (local, or a wired one from another crate) is a context
            // whose wiring we can re-check; skip an impl on another foreign type (e.g.
            // `impl … for Router<Arc<App>>`) or a type parameter. Such a foreign wrapper (where the
            // CGP consumer failure sits several `where`-clause hops down rather than in a direct
            // supertrait) is [`WrapperChain`](super::WrapperChain)'s job.
            if !is_context_adt(tcx, context) {
                continue;
            }

            // The error the programmer actually wrote is the impl's *own* trait: the wrapper (e.g.
            // `CanHandleApiSend<Api>`), not the CGP consumer supertrait it reduces to. That
            // original obligation heads the dependency tree and names the diagnostic, so the reader
            // sees the failure at their own code; the CGP consumer it depends on follows as the
            // next node. Being a distinct trait from that supertrait, the wrapper's error is
            // reported on its own rather than de-duplicated into the `check_components!` entry for
            // the supertrait.
            let obligation: ty::PolyTraitClause<'_> = ty::Binder::dummy(trait_ref).upcast(tcx);
            if let Some(found) = self.wrapper_consumer_causes(obligation, context) {
                return Some(Resolved {
                    context: context.to_string(),
                    consumers: vec![trait_ref.print_only_trait_path().to_string()],
                    // A type is a context where it carries wiring. That of a consumer trait is
                    // always named as one, as the walk from its check names it.
                    subject_is_context: matches!(found.class, ResolvedClass::Consumer(_))
                        || carries_wiring(tcx, context),
                    class: found.class,
                    causes: found.causes,
                    growing: found.growing,
                });
            }
        }
        None
    }
}

impl HasAnchorRule for ImplSite {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::ImplSite,
        gate: unmet_obligation,
        at_call: false,
    };
}

/// Recover a dependency named directly in an impl's own `where` clause, at the bound one of the
/// primary `spans` lies on: an unmet bound on a *concrete* context ([`is_context_adt`]) whose trait
/// is a CGP consumer (`where Inner: CanCompute` on a provider, `where App: CanRun` on a wrapper of
/// another type) or a lookup in the context's table ([`is_lookup_of_other_key`]). Walked as the
/// obligation it is, a consumer trait yields that context's own root-cause tree: the same
/// `Resolved` the context's `check_components!` entry produces, so the two de-duplicate. `None`
/// when no such bound lies at the caret, or when the walk finds no cause behind one. A normal
/// provider's dependencies bind the *generic* context (`Ctx: HasName`, `Self` a type parameter),
/// which is no context ADT, so this fires only on a concrete one.
#[cgp_fn]
#[uses(HasTcx<'tcx>, ResolveLeaves<'tcx>)]
fn where_bound_on_context<'tcx>(&self, impl_did: DefId, spans: &[Span]) -> Option<Resolved> {
    let tcx = self.tcx();
    let impl_ref = tcx
        .impl_trait_ref(impl_did)
        .instantiate_identity()
        .skip_norm_wip();
    for &(clause, bound_span) in tcx.clauses_of(impl_did).clauses {
        if !spans.iter().any(|&span| bound_span.overlaps(span)) {
            continue;
        }
        let Some(bound) = clause.as_trait_clause() else {
            continue;
        };
        let trait_ref = bound.skip_binder().trait_ref;
        if !is_context_adt(tcx, trait_ref.self_ty()) {
            continue;
        }
        if consumer_provider_trait(tcx, trait_ref.def_id).is_none()
            && !is_lookup_of_other_key(tcx, impl_ref, trait_ref)
        {
            continue;
        }
        if holds(tcx, bound) {
            continue;
        }
        if let Some(mut resolved) = self.resolve_leaves(bound) {
            class_for(tcx, bound).apply(&mut resolved);
            return Some(resolved);
        }
    }
    None
}

/// Whether `bound`, of the impl of `impl_ref`, looks up an entry in a table for another key than
/// the one that the impl itself writes an entry for.
///
/// An entry that requires its own key of another table forwards to that table, as the arrow of
/// `delegate_components!` does. The anchor of such an entry reads its failure as that of the
/// component that the entry wires.
fn is_lookup_of_other_key<'tcx>(
    tcx: TyCtxt<'tcx>,
    impl_ref: ty::TraitRef<'tcx>,
    bound: ty::TraitRef<'tcx>,
) -> bool {
    is_cgp_item(
        tcx,
        bound.def_id,
        DELEGATE_COMPONENT_TRAIT,
        CGP_COMPONENT_CRATE,
    ) && (bound.def_id != impl_ref.def_id || bound.args.type_at(1) != impl_ref.args.type_at(1))
}

/// What the walks from the supertraits of a wrapper trait found.
struct WrapperCauses {
    /// Whether the wrapper is itself a CGP consumer trait, as a class for the wording of the
    /// header.
    class: ResolvedClass,
    /// The causes behind every supertrait, headed by the wrapper.
    causes: Causes<RealLeaf>,
    /// The first larger requirement of the first of these lookups that grows.
    growing: Option<String>,
}

/// Recover the causes of each unmet supertrait of a wrapper obligation `Self: Wrapper` that is a
/// CGP consumer trait or a blanket trait, whose `Self` is the `context` [`ImplSite`] read, each
/// tree headed by the wrapper's own `trait impl` node. `None` when no such supertrait is unmet for
/// a cause that the walk finds, so a plain bound like `Send` is skipped rather than mis-recovered.
#[cgp_fn]
#[uses(HasTcx<'tcx>, ResolveLeaves<'tcx>, CanMergeCauses)]
#[use_type(
    HasLeafType.{Leaf = Leaf},
    HasChainTypes.{open ChainNode},
    CanMergeCauses.{open Causes},
)]
fn wrapper_consumer_causes<'tcx>(
    &self,
    obligation: ty::PolyTraitClause<'tcx>,
    context: ty::Ty<'tcx>,
) -> Option<WrapperCauses> {
    let tcx = self.tcx();
    let trait_ref = obligation.skip_binder().trait_ref;
    let wrapper = trait_ref.print_only_trait_path().to_string();
    let wrapper_node = DepNode::Trait {
        trait_ref: wrapper,
        subject: Subject::Type(context.to_string()),
    };

    let mut causes: Vec<Causes<RealLeaf>> = Vec::new();
    let mut growing: Option<String> = None;
    // Each supertrait the wrapper trait carries, instantiated for this `Self`. A CGP consumer trait
    // among them that does not hold is the wiring failure the wrapper surfaces.
    for &(clause, _) in tcx
        .explicit_super_clauses_of(trait_ref.def_id)
        .skip_binder()
    {
        let concrete = clause.instantiate_supertrait(tcx, ty::Binder::dummy(trait_ref));
        let Some(sup) = concrete.as_trait_clause() else {
            continue;
        };
        if tcx.erase_and_anonymize_regions(sup.skip_binder().self_ty()) != context {
            continue;
        }
        if holds(tcx, sup) {
            continue;
        }
        // Only a CGP trait supertrait is the wiring failure the wrapper surfaces; a plain
        // supertrait such as `Send` is not. That is either a CGP *component* consumer trait, or a
        // `#[cgp_fn]` / `#[blanket_trait]` blanket-impl trait (`impl<Context> Trait for Context
        // where Self: HasField<…>`), whose failing bound has a recoverable cause down the blanket's
        // `where` clause. Walk the supertrait obligation directly in either case.
        let sup_did = sup.skip_binder().trait_ref.def_id;
        if consumer_provider_trait(tcx, sup_did).is_none() && !is_blanket_trait(tcx, sup_did) {
            continue;
        }
        let Some(resolved) = self.resolve_leaves(sup) else {
            continue;
        };
        causes.push(resolved.causes);
        growing = growing.or(resolved.growing);
    }

    if causes.is_empty() {
        return None;
    }
    // Head each recovered path with the wrapper hop, so the CGP chain hangs beneath the trait the
    // programmer wrote. The union keeps one cause per distinct leaf, so alternative paths to one
    // cause survive rather than only the first supertrait's.
    let causes = self.union_causes(causes).headed_by(&wrapper_node);
    // Whether the wrapper trait is a CGP *consumer* trait or a plain wrapper, decided by its
    // fingerprint: a consumer trait carries a blanket impl routing to a provider trait
    // (`consumer_provider_trait`), while a hand-written wrapper like `CanHandleApiSend` has only
    // its concrete impl. This picks `the consumer trait` vs `the trait` in the header.
    let class = if consumer_provider_trait(tcx, trait_ref.def_id).is_some() {
        ResolvedClass::Consumer(ConsumerFailure)
    } else {
        ResolvedClass::Wrapper(WrapperFailure)
    };
    Some(WrapperCauses {
        class,
        causes,
        growing,
    })
}
