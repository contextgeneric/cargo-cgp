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
use rustc_hir::def::DefKind;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::context_candidates::context_candidates_from_spans;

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
/// for a builder step ([`class_for`]). The tool tries it after the call anchors. `None` when the
/// diagnostic names no local blanket trait whose only generic is `Self`, or no candidate context
/// fails one resolvably.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md`.
#[cgp_impl(new UseSiteBlanketTrait)]
#[uses(ResolveFromNamedTrait<'tcx>)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        self.resolve_from_named_trait(&input.spans, input.primary_spans, TraitKind::Blanket)
    }
}

impl HasAnchorRule for UseSiteBlanketTrait {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::UseSiteBlanketTrait,
        // The gate is deliberate: an `E0599` method call is the call-site anchor's, and a generic
        // consumer's method call whose deep trait bound is only a note must stay declined when its
        // dispatch parameter is unrecoverable, rather than latch onto that transitive trait (see
        // `generic_consumer_unwritten_arg`).
        gate: trait_bound,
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

/// Recover the context and the named trait of `kind` from the diagnostic's places, seed
/// `Ctx: Trait`, and walk it: the shared body of the two anchors above. A [`TraitKind::Blanket`]
/// result has the wrapper class or a builder step's, since such a trait is not a CGP component.
///
/// `places` are all of the diagnostic's, which name the trait and the definitions. `caret` holds
/// the primary ones alone. The failing value can only be there, since a note can point at a body
/// that the failure passed through, such as a provider's.
#[cgp_fn]
#[uses(HasTcx<'tcx>, ResolveLeaves<'tcx>)]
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
        // `count() == 1` is `Self` alone, so the obligation is simply `Ctx: Trait` (no params).
        if tcx.generics_of(trait_did).count() != 1 {
            continue;
        }
        let (first, second) = if builder_step_marker(tcx, trait_did).is_some() {
            (&from_expressions, &from_definitions)
        } else {
            (&from_definitions, &from_expressions)
        };
        for &context in first.iter().chain(second) {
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
        let is_consumer = consumer_provider_trait(tcx, did).is_some();
        let matches = match kind {
            TraitKind::CgpConsumer => is_consumer,
            TraitKind::Blanket => !is_consumer && is_blanket_trait(tcx, did),
        };
        if !matches {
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
