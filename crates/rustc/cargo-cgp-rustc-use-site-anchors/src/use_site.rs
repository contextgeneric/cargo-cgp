//! The by-component use-site anchor: re-checking each wired component that the failing code names.

use cargo_cgp_cause::{CanMergeCauses, Causes, ChainNode, HasChainTypes, HasLeafType};
use cargo_cgp_leaf::{ConsumerFailure, Leaf, Resolved, ResolvedClass};
use cargo_cgp_rustc_anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, HasAnchorRule,
    unmet_obligation,
};
use cargo_cgp_rustc_components::{component_params, marker_to_consumer};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_seeds::consumer_obligation;
use cargo_cgp_rustc_solver::holds;
use cargo_cgp_rustc_spine::{is_nil, is_path_cons, path_cons_parts};
use cargo_cgp_rustc_walk::ResolveLeaves;
use cargo_cgp_rustc_wiring_entries::wiring_entries;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _};

use crate::context_candidates::context_candidates_from_spans;
use crate::named_traits::NamedTraits;

/// The by-component use-site anchor: resolves the root cause(s) of a CGP wiring failure reported at
/// a *use site* rather than a `check_components!` entry: a consumer-method call (`E0599`) or any
/// other diagnostic whose obligation is not recoverable from a check impl. There is no check impl
/// to anchor on, so the context type is recovered from a diagnostic span that lands on a local
/// struct/enum definition. Of the components which that context wires through its
/// `DelegateComponent` impls, the anchor re-checks each one that the failing code names. That is
/// the one whose method the code calls, or without such a call each one with a span on one of its
/// two traits. One with parameters that its entry does not give is left out. Each one that cannot
/// be used contributes its dependency tree.
///
/// `None` when no context is found, or when no component that is re-checked fails resolvably. An
/// error on a plain trait, for which rustc points at the context's definition too, names no
/// component. `NamedTraits` says what counts as a call and as a span here.
#[cgp_impl(new UseSite)]
#[uses(HasTcx<'tcx>, ResolveLeaves<'tcx>, CanMergeCauses)]
#[use_type(
    HasLeafType.{Leaf = Leaf},
    HasChainTypes.{open ChainNode},
    CanMergeCauses.{open Causes},
)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        let tcx = self.tcx();
        let named = NamedTraits::read(tcx, input);
        // The spans can land on several types of the program, so try each candidate and keep the
        // first that actually wires a failing component.
        for context in context_candidates_from_spans(tcx, &input.spans) {
            let called = named.called_on(tcx, context);
            let mut causes: Vec<Causes> = Vec::new();
            let mut consumers: Vec<String> = Vec::new();
            let mut growing: Option<String> = None;
            for (marker, params) in delegated_check_targets(tcx, context) {
                // Map the wired marker to its consumer trait and walk the real obligation
                // `Ctx: Consumer<params…>`, not a `CanUseComponent`/`IsProviderFor` wrapper.
                // `params` is `()` for an ordinary (non-dispatched) component, or the recovered
                // dispatch value for an `open`-dispatched one; a component whose form holds is
                // skipped.
                let Some((consumer_did, provider_did)) = marker_to_consumer(tcx, marker) else {
                    continue;
                };
                let is_named = if called.is_empty() {
                    named.is_noted(tcx, consumer_did) || named.is_noted(tcx, provider_did)
                } else {
                    called.contains(&consumer_did)
                };
                if !is_named || !named.is_required_of(tcx, consumer_did, context) {
                    continue;
                }
                let Some(top) = consumer_obligation(tcx, context, consumer_did, params) else {
                    continue;
                };
                if holds(tcx, top) {
                    continue;
                }
                if let Some(resolved) = self.resolve_leaves(top) {
                    for consumer in resolved.consumers {
                        if !consumers.contains(&consumer) {
                            consumers.push(consumer);
                        }
                    }
                    // Unioned below, so a cause that several entries reach, such as two types of
                    // one component, keeps the path of each rather than only the first's.
                    causes.push(resolved.causes);
                    growing = growing.or(resolved.growing);
                }
            }
            if !causes.is_empty() {
                return Some(Resolved {
                    context: tcx.erase_and_anonymize_regions(context).to_string(),
                    consumers,
                    // A use-site failure recovers CGP consumer traits from the context's wired
                    // markers.
                    class: ResolvedClass::Consumer(ConsumerFailure),
                    // The subject is the checked context itself.
                    subject_is_context: true,
                    causes: self.union_causes(causes),
                    growing,
                });
            }
        }
        None
    }
}

impl HasAnchorRule for UseSite {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::UseSite,
        gate: unmet_obligation,
        at_call: false,
    };
}

/// The `(marker, params)` pairs a use-site failure re-checks (each mapped to its real consumer
/// obligation `Ctx: Consumer<params…>`), read from the context's `DelegateComponent<Key>` impls. A
/// `DelegateComponent` key is one of three shapes, and each yields a different re-check:
///
/// - A **bare component marker** (`ItemEncoderComponent`) re-checks with the unit parameter `()`,
///   the parameterless form an ordinary component's use-site failure exercises, *unless* the same
///   component is `open`-dispatched (below), in which case its `()` form is meaningless (there is
///   no unit-keyed value) and would report a spurious `@Component.()` redirect, or the component
///   has type parameters, whose values a bare marker does not carry, so it is skipped.
/// - An **`open`-dispatch redirect path** (`PathCons<ItemEncoderComponent, PathCons<Value, Nil>>`,
///   emitted by an `@Component.Value:` entry) is *not* a component marker: re-checking it as one
///   reports the internal `PathCons` spine as a bogus consumer trait. Instead the real dispatch
///   parameter is recovered from the path, re-checking the consumer obligation `Ctx:
///   Consumer<Value>` so the failure is traced with the value the context actually wired (a longer,
///   non-two-segment path is skipped rather than mis-rendered).
/// - A **blanket-forwarding key**, a bare type parameter (`__Key__`), is the impl a `namespace …;`
///   join emits (`impl<__Key__> DelegateComponent<__Key__> for Ctx`), which forwards *every* lookup
///   to the namespace rather than naming a concrete component. It is not a real wired key, and
///   re-checking a free parameter bottoms out on `__Key__: Sized` noise under a bogus `__Key__`
///   consumer-trait header, so it is skipped (as the generic-catch-all `open` value is). The
///   context's concrete wiring lives in the namespace, out of this per-context view, so a pure
///   namespace join yields no target and the use-site resolver declines rather than fabricate a
///   cause.
fn delegated_check_targets<'tcx>(
    tcx: TyCtxt<'tcx>,
    context: Ty<'tcx>,
) -> Vec<(Ty<'tcx>, Ty<'tcx>)> {
    let context = tcx.erase_and_anonymize_regions(context);

    // The entries of another instance of a generic context are not this context's.
    let keys: Vec<Ty<'tcx>> = wiring_entries(tcx, context)
        .filter(|entry| tcx.erase_and_anonymize_regions(entry.table) == context)
        .map(|entry| tcx.erase_and_anonymize_regions(entry.key))
        .collect();

    // The components reached through an `open`-dispatch redirect, so a bare marker for one of them
    // is not also re-checked with the spurious `()` parameter.
    let dispatched: Vec<Ty<'tcx>> = keys
        .iter()
        .filter_map(|&key| open_dispatch_target(tcx, key).map(|(comp, _)| comp))
        .collect();

    let mut targets = Vec::new();
    for &key in &keys {
        if let Some((comp, value)) = open_dispatch_target(tcx, key) {
            // A generic catch-all open entry (`<'a, T> &'a T: SerializeDeref`) keeps a free type
            // parameter in its recovered value; re-checking `Ctx: Consumer<&T>` bottoms out
            // on `T: Sized` noise rather than a real gap, and every concrete value the entry serves
            // is re-checked through its own entry, so skip it.
            if !value.has_param() {
                targets.push((comp, value));
            }
        } else if !is_path_cons(tcx, key)
            && !dispatched.contains(&key)
            && !key.has_param()
            && component_params(tcx, key).is_empty()
        {
            // A bare marker with no free parameter is a concrete wired component. A key that *is*
            // (or contains) a free parameter is the `namespace …;` blanket forwarding (`__Key__`),
            // not a real component, so it is dropped rather than re-checked into `__Key__: Sized`
            // noise. A component with type parameters is skipped too: the bare marker carries no
            // parameter values, and re-checking it with `()` as one would assert an obligation
            // nothing in the program asks for (`CanRaiseError<()>`).
            targets.push((key, tcx.types.unit));
        }
    }
    targets
}

/// Recover the `(component, value)` an `open`-dispatch redirect key stands for (the two-segment
/// path an `@Component.Value:` wiring entry emits), so a use-site re-check can use the real
/// dispatch value rather than the raw path. The key is
/// `PathCons<Component, PathCons<Value, Tail>>`, where `Tail` is the `Nil` terminator or the
/// generic wildcard the macro leaves for prefix matching; both mark a two-segment key. `None` when
/// `key` is not such a path: a bare marker, or a genuine three-plus-segment namespace route (whose
/// `Tail` is a further `PathCons`), which the caller skips rather than mis-render.
fn open_dispatch_target<'tcx>(tcx: TyCtxt<'tcx>, key: Ty<'tcx>) -> Option<(Ty<'tcx>, Ty<'tcx>)> {
    let comp_rest = path_cons_parts(tcx, key)?;
    let value_rest = path_cons_parts(tcx, comp_rest.1)?;
    if !is_path_terminator(tcx, value_rest.1) {
        return None;
    }
    Some((comp_rest.0, value_rest.0))
}

/// Whether `ty` ends a `PathCons` spine at the second segment: either CGP's `Nil` terminator or the
/// generic wildcard parameter the `open` expansion leaves as the tail (so the entry
/// prefix-matches). A further `PathCons` here means the path has a third segment, so it is not a
/// two-segment key.
fn is_path_terminator(tcx: TyCtxt<'_>, ty: Ty<'_>) -> bool {
    is_nil(tcx, ty) || matches!(ty.kind(), ty::Param(_))
}
