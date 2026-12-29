//! The by-consumer and by-blanket-trait use-site anchors: walking a trait the diagnostic names.

use cargo_cgp_leaf::Resolved;
use cargo_cgp_rustc_anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, HasAnchorRule,
    trait_bound, unmet_obligation,
};
use cargo_cgp_rustc_blanket_traits::is_blanket_trait;
use cargo_cgp_rustc_builder_steps::builder_step_marker;
use cargo_cgp_rustc_call_seeds::contexts_at_spans;
use cargo_cgp_rustc_components::consumer_provider_trait;
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_seeds::consumer_obligation;
use cargo_cgp_rustc_solver::holds;
use cargo_cgp_rustc_walk::{ResolveLeaves, class_for};
use cargo_cgp_rustc_wired_types::is_local_adt;
use cgp::prelude::*;
use rustc_errors::codes::E0599;
use rustc_hir::def::DefKind;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::context_candidates::context_candidates_from_spans;
use crate::named_traits::NamedTraits;

/// The by-consumer use-site anchor: resolves a use-site failure from the **consumer trait** the
/// diagnostic names, which reaches a namespace-joined context. The tool tries it after
/// [`UseSite`](super::UseSite). It is restricted to a local consumer whose only generic is `Self`.
/// `None` when the diagnostic names no such trait, or no candidate context fails one resolvably.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md`.
#[cgp_impl(new UseSiteConsumer)]
#[uses(ResolveFromNamedTrait<'tcx>)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        self.resolve_from_named_trait(&input.spans, input.primary_spans, TraitKind::CgpConsumer)
    }
}

impl HasAnchorRule for UseSiteConsumer {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::UseSiteConsumer,
        gate: unmet_obligation,
        at_call: false,
    };
}

/// The by-blanket-trait use-site anchor: resolves a use-site failure from a `#[cgp_fn]` /
/// `#[blanket_trait]` **blanket trait** the diagnostic names, headed `[CGP-E003]`, or `[CGP-E051]`
/// for a builder step ([`class_for`]). The tool tries it after the call anchors.
///
/// For a bound, the trait is a local one that a place of the diagnostic is on. For a method call
/// (`E0599`), it is one of any crate that a place is on and whose method the call names. A note
/// alone can point at a trait further down, which the call does not mean (see
/// `generic_consumer_unwritten_arg`). The context of a call comes from the definitions alone,
/// since the expression at the caret is not the receiver. A builder step is left out there: its
/// receiver is a partial record, whose definition has the place of the full one (see
/// `builder_chains_diverge`).
///
/// `None` when the diagnostic names no such trait whose only generic is `Self`, or no candidate
/// context fails one resolvably.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md`.
#[cgp_impl(new UseSiteBlanketTrait)]
#[uses(HasTcx<'tcx>, ResolveFromNamedTrait<'tcx>, ResolveTraitOn<'tcx>)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        if input.code == Some(E0599) {
            let tcx = self.tcx();
            let named = NamedTraits::read(tcx, input);
            let called: Vec<DefId> = tcx
                .all_traits_including_private()
                .filter(|&did| named.is_called(tcx, did) && named.is_noted(tcx, did))
                .filter(|&did| TraitKind::Blanket.is_kind_of(tcx, did))
                .filter(|&did| builder_step_marker(tcx, did).is_none())
                .collect();
            let contexts = context_candidates_from_spans(tcx, &input.spans);
            return called
                .into_iter()
                .find_map(|did| self.resolve_trait_on(did, &contexts));
        }
        self.resolve_from_named_trait(&input.spans, input.primary_spans, TraitKind::Blanket)
    }
}

impl HasAnchorRule for UseSiteBlanketTrait {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::UseSiteBlanketTrait,
        gate: |input| trait_bound(input) || unmet_obligation(input) && input.code == Some(E0599),
        at_call: false,
    };
}

/// Which local trait an anchor recovers from the diagnostic's spans.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TraitKind {
    /// A CGP consumer trait: walked as-is, headed `[CGP-E001] the consumer trait …`.
    CgpConsumer,
    /// A `#[cgp_fn]`/`#[blanket_trait]` blanket trait that is not a CGP component: headed
    /// `[CGP-E003] the trait …`, or `[CGP-E051]` for a builder step.
    Blanket,
}

impl TraitKind {
    /// Whether `trait_did` is of this kind.
    fn is_kind_of(self, tcx: TyCtxt<'_>, trait_did: DefId) -> bool {
        let is_consumer = consumer_provider_trait(tcx, trait_did).is_some();
        match self {
            Self::CgpConsumer => is_consumer,
            Self::Blanket => !is_consumer && is_blanket_trait(tcx, trait_did),
        }
    }
}

/// Recover the context and the named trait of `kind` from the diagnostic's places, seed
/// `Ctx: Trait`, and walk it: the shared body of the two anchors above. A [`TraitKind::Blanket`]
/// result has the wrapper class or a builder step's, since such a trait is not a CGP component.
///
/// `places` are all of the diagnostic's, which name the trait and the definitions. `caret` holds
/// the primary ones alone. The failing value can only be there, since a note can point at a body
/// that the failure passed through, such as a provider's.
#[cgp_fn]
#[uses(HasTcx<'tcx>, ResolveTraitOn<'tcx>)]
fn resolve_from_named_trait<'tcx>(
    &self,
    places: &[Span],
    caret: &[Span],
    kind: TraitKind,
) -> Option<Resolved> {
    let tcx = self.tcx();
    // The failing context, from a struct-definition span (an `E0599` "method not found for this
    // struct"), unioned with the *expression* whose type fails (a bound's `E0277` on a call
    // argument, whose context sits on no struct-definition span; see [`contexts_at_spans`]). A
    // builder step runs on the value its call passes. A struct-definition span names a struct whose
    // definition a note or help points at, such as the builder's target. A step therefore tries the
    // expressions first.
    let from_definitions = context_candidates_from_spans(tcx, places);
    let from_expressions = contexts_at_spans(tcx, caret);
    for trait_did in local_traits_from_spans(tcx, places, kind) {
        let (first, second) = if builder_step_marker(tcx, trait_did).is_some() {
            (&from_expressions, &from_definitions)
        } else {
            (&from_definitions, &from_expressions)
        };
        let resolved = self.resolve_trait_on(trait_did, first);
        if let Some(resolved) = resolved.or_else(|| self.resolve_trait_on(trait_did, second)) {
            return Some(resolved);
        }
    }
    None
}

/// The failure of `trait_did` on the first of `contexts` that is a type of the program and lacks
/// it for a cause. `None` for a trait with a parameter beside `Self`, whose value no place gives.
#[cgp_fn]
#[uses(HasTcx<'tcx>, ResolveLeaves<'tcx>)]
fn resolve_trait_on<'tcx>(&self, trait_did: DefId, contexts: &[Ty<'tcx>]) -> Option<Resolved> {
    let tcx = self.tcx();
    // `count() == 1` is `Self` alone, so the obligation is simply `Ctx: Trait` (no params).
    if tcx.generics_of(trait_did).count() != 1 {
        return None;
    }
    for &context in contexts {
        if !is_local_adt(context) {
            continue;
        }
        let Some(top) = consumer_obligation(tcx, context, trait_did, tcx.types.unit) else {
            continue;
        };
        if holds(tcx, top) {
            continue;
        }
        if let Some(mut resolved) = self.resolve_leaves(top) {
            class_for(tcx, top).apply(&mut resolved);
            return Some(resolved);
        }
    }
    None
}

/// The local traits of `kind` the diagnostic's spans reference: a trait a use-site `E0599`/`E0277`
/// names in a `` `Trait` defines an item … `` note or a `required for … to implement `Trait`` note,
/// whose span points at the trait definition. A trait qualifies when it is defined in this crate
/// and its definition span contains one of the diagnostic's spans, and either it is a CGP consumer
/// ([`TraitKind::CgpConsumer`], paired with a provider via [`consumer_provider_trait`]) or a local
/// non-consumer blanket-impl trait ([`TraitKind::Blanket`], the `#[cgp_fn]`/`#[blanket_trait]`
/// shape). The generated provider and getter traits and plain non-CGP traits carry neither pairing
/// nor a local blanket impl of the required shape and are filtered out.
///
/// A builder step's traits come first, in definition order like the rest. A step called through
/// its trait path names both the step's trait and its source function's trait in its spans. The
/// step's blanket impl requires the source's trait, so the step's obligation is the call's.
fn local_traits_from_spans(tcx: TyCtxt<'_>, spans: &[Span], kind: TraitKind) -> Vec<DefId> {
    let mut traits = Vec::new();
    for local in tcx.hir_crate_items(()).definitions() {
        let did = local.to_def_id();
        if !matches!(tcx.def_kind(did), DefKind::Trait) {
            continue;
        }
        if !kind.is_kind_of(tcx, did) {
            continue;
        }
        let def_span = tcx.def_span(did);
        if spans.iter().any(|&span| def_span.contains(span)) {
            traits.push(did);
        }
    }
    traits.sort_by_key(|&did| builder_step_marker(tcx, did).is_none());
    traits
}
