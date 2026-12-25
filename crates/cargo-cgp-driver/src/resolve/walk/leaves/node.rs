//! Resolving one node of the dependency graph, memoized at every node.

use cargo_cgp_cause::{CanNameFieldlessVariant as _, ChainNode};
use cargo_cgp_facts::{
    CanFindProviderTrait as _, CanReadComponentKey as _, CanReadProviderContext as _,
    CanReadTraitRef as _,
};
use cargo_cgp_leaf::RealLeaf;
use cargo_cgp_partial::CanReadPartial as _;
use cargo_cgp_walk::{
    CanBuildNodeKey as _, CanEraseLifetimes as _, CanFingerprint as _, CanRecognizeContext as _,
    CanRecognizeTypeError as _,
};
use cargo_cgp_wiring_overflow::WiringOverflow;
use rustc_data_structures::fingerprint::Fingerprint;
use rustc_data_structures::fx::FxHashSet;
use rustc_middle::ty::{self, Ty, TyCtxt};

use crate::resolve::cache::{NodeKey, ResolveCache, SubCause, SubResult};
use crate::resolve::ctx::RustcCx;
use crate::resolve::label::{dispatch_hop, dispatch_step_hop, label_for};
use crate::resolve::query::{dispatch_step_payload, is_nil};
use crate::resolve::walk::{
    NodeStep, asked_parts, growing_lookup, is_has_field, provider_step, select_children,
    terminal_result,
};

/// Bound on how deep the dependency-graph walk descends before giving up, so a pathological or
/// cyclic wiring cannot make it loop. Each logical wiring hop expands to several walk frames: a
/// consumer obligation, the delegation-routing provider obligation, a `RedirectLookup`, the real
/// provider obligation, then the next consumer, so a deeply nested data type (e.g. a
/// `Vec<Vec<record>>` threaded through iterator/deref/record providers) reaches its root cause only
/// tens of frames down. The bound is set well above that so a genuine chain resolves rather than
/// declining to the raw fallback, but not so high that a *divergent* wiring grinds through the
/// trait solver at every frame for a long time before giving up. A divergent wiring's obligations
/// keep growing without ever exactly repeating, so the cycle guard cannot catch it.
pub const MAX_DEPTH: u32 = 256;

/// Resolve one node of the dependency graph to its owned, node-rooted sub-causes, memoized in the
/// context's cache. `pred` is the (already region-erased) failing obligation, `parent` the trait of
/// the obligation directly above it (needed only to classify a terminal leaf), `context` the root
/// context, and `prefix` the chain of ancestors above `pred` (for the cycle guard and the reuse
/// disjointness check). A `HasField`, or an obligation with no satisfying impl, or a foreign bound
/// with nothing context-side to follow, is a terminal leaf; anything else descends into the unmet
/// `where`-obligations of the impl that would satisfy it. Only complete (untainted) non-terminal
/// nodes are cached.
pub fn resolve_node<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    pred: ty::PolyTraitClause<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
    context: Ty<'tcx>,
    prefix: &[ty::PolyTraitClause<'tcx>],
    depth: u32,
) -> SubResult {
    let tcx = cx.tcx;
    let erased = cx.erase_lifetimes(pred);
    if let Some(cut) = guard_cut(cx, erased, parent, prefix, depth) {
        return cut;
    }
    let context = rooted_context(cx, erased, context);
    let key = cx.node_key(erased, context);
    if let Some(cached) = reusable_cached(cx, &key, prefix) {
        return cached;
    }

    let self_fp = cx.fingerprint(erased);
    let leaf_ref = erased.skip_binder().trait_ref;

    // An obligation holding a `{type error}` names a type an earlier error left unresolved. Such a
    // type unifies with anything, so walking into it can only invent causes or loops; the earlier
    // error is the cause, and the branch ends here with nothing to report.
    if cx.holds_type_error(erased) {
        return SubResult::empty(self_fp);
    }

    // A `HasField` completes a path directly: a terminal leaf, not cached (its classification can
    // read its parent, which lies outside a leaf-rooted subtree, and it is cheap to re-derive).
    if is_has_field(cx, erased) {
        return terminal_result(cx, erased, leaf_ref, parent, context, self_fp);
    }

    match select_children(cx, erased, parent, context, self_fp) {
        NodeStep::Terminal(result) => result,
        NodeStep::Complete(result) => {
            cache_if_complete(cx.cache, key, with_own_dispatch_hop(tcx, erased, result))
        }
        NodeStep::Descend(children) => {
            let result = merge_children(cx, erased, context, prefix, depth, children, self_fp);
            cache_if_complete(cx.cache, key, result)
        }
    }
}

/// The cut result of a node the walk must not enter: past the depth cap, or an obligation already
/// among its ancestors.
pub fn guard_cut<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    erased: ty::PolyTraitClause<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
    prefix: &[ty::PolyTraitClause<'tcx>],
    depth: u32,
) -> Option<SubResult> {
    // Depth cap: a divergent wiring the cycle guard cannot catch (obligations that keep growing
    // without repeating) is cut here. The cut flags the subtree incomplete so it is never cached.
    if depth > MAX_DEPTH {
        return Some(SubResult::cut(growing_lookup(cx.tcx, prefix)));
    }

    // Cycle guard: if this exact obligation already appears among its own ancestors, the wiring
    // loops (a `UseContext` cycle routes `Ctx: CanUseComponent<C>` straight back to itself), so
    // this branch carries no new root cause, so stop rather than descend the loop. Regions are
    // erased so a loop that only differs by lifetime is still seen. The cut flags the subtree
    // incomplete, which propagates up so no ancestor whose result depended on the cut is cached.
    if prefix
        .iter()
        .any(|ancestor| cx.erase_lifetimes(*ancestor) == erased)
    {
        return Some(SubResult::cut(WiringOverflow::Cycle {
            closing: parent.and_then(|parent| {
                let grandparent = prefix.len().checked_sub(2).map(|at| prefix[at]);
                provider_step(cx.tcx, grandparent, parent, erased)
            }),
        }));
    }
    None
}

/// The context a node is about, given the `context` above it.
///
/// Cross-context handoff: a consumer obligation whose `Self` is a *different* context is the
/// cross-context dependency shape: one context's wiring depends on a concrete other context.
/// Re-root the subtree at that context, so its nodes are labeled and classified against the context
/// they are actually about: a consumer node reads `for context Inner` (not a plain foreign bound),
/// its delegation-routing hop is recognized as routing and dropped, and its getter leaf decodes to
/// a missing field rather than an opaque bound. Re-rooting also keys this node identically to that
/// context's own walk, so the two share the cache. This only fires cross-context; in single-context
/// wiring every consumer obligation is already on the root context.
///
/// Partial value's target: a partial value forwards every component to its target, the struct or
/// enum it builds or matches. A consumer call on a builder therefore looks its provider up in the
/// target's wiring. The lookup yields a provider-trait obligation on the target, with the partial
/// value as its context ([`is_forwarded_to_target`]). Re-rooting that obligation at the target
/// makes the target's missing entry read as missing wiring on the target. Without it, the target
/// reads as "not a provider".
pub fn rooted_context<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    erased: ty::PolyTraitClause<'tcx>,
    context: Ty<'tcx>,
) -> Ty<'tcx> {
    let asked = asked_parts(cx, erased);
    if asked.owner != context
        && ((cx.can_be_context(asked.owner) && cx.provider_trait_of(asked.trait_did).is_some())
            || is_forwarded_to_target(cx, erased, context))
    {
        asked.owner
    } else {
        context
    }
}

/// Whether `erased` is the provider-trait obligation that a partial value's forwarding yields. Its
/// trait is then a provider trait, with `context` as its context and the target of `context`, a
/// partial value, as its `Self`.
///
/// Postcondition: `true` only when `read_partial(context)` reads a partial value whose target is
/// `erased`'s `Self`, and `erased` asks that provider to serve `context`.
pub fn is_forwarded_to_target<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    erased: ty::PolyTraitClause<'tcx>,
    context: Ty<'tcx>,
) -> bool {
    let asked = asked_parts(cx, erased);
    cx.component_key_of(asked.trait_did).is_some()
        && cx.provider_context(cx.trait_ref_of(erased)) == Some(context)
        && cx
            .read_partial(context)
            .is_some_and(|partial| partial.target == asked.owner)
}

/// The cached result for `key`, when it may be reused under these ancestors.
///
/// Interior-cache consult. Only complete non-terminal nodes are ever stored, so this hits only a
/// fully-explored subtree; reuse it only when no current ancestor lies inside it, since otherwise
/// splicing it would keep a branch a fresh walk's cycle guard would cut here.
pub fn reusable_cached<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    key: &NodeKey,
    prefix: &[ty::PolyTraitClause<'tcx>],
) -> Option<SubResult> {
    let cached = cx.cache.get(key)?;
    let reusable = prefix.iter().all(|ancestor| {
        let ancestor = cx.fingerprint(cx.erase_lifetimes(*ancestor));
        !cached.reachable.contains(&ancestor)
    });
    reusable.then_some(cached)
}

/// Merge the children's subtrees, prepending this node's hop to each sub-path.
pub fn merge_children<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    erased: ty::PolyTraitClause<'tcx>,
    context: Ty<'tcx>,
    prefix: &[ty::PolyTraitClause<'tcx>],
    depth: u32,
    children: Vec<ty::PolyTraitClause<'tcx>>,
    self_fp: Fingerprint,
) -> SubResult {
    let tcx = cx.tcx;
    let leaf_ref = erased.skip_binder().trait_ref;
    let node_hop = label_for(tcx, erased, context);
    let child_prefix: Vec<_> = prefix
        .iter()
        .copied()
        .chain(std::iter::once(erased))
        .collect();
    let mut causes: Vec<SubCause> = Vec::new();
    let mut reachable: FxHashSet<Fingerprint> = FxHashSet::default();
    reachable.insert(self_fp);
    let mut incomplete = false;
    let mut cut: Option<WiringOverflow> = None;
    for child in children {
        // A dispatch walk's step has no hop of its own: it names the variant only for the child
        // that is the variant's own bound.
        let step_hop = node_hop
            .is_none()
            .then(|| dispatch_hop(tcx, erased, child))
            .flatten();
        // A fieldless variant's payload is `Nil`, which the hops below its step name as such.
        let fieldless = step_hop
            .as_ref()
            .and_then(|_| fieldless_step_variant(tcx, erased));
        let child_hop = node_hop.clone().or(step_hop);
        let sub = resolve_node(cx, child, Some(leaf_ref), context, &child_prefix, depth + 1);
        incomplete |= sub.incomplete;
        // A cycle explains a lookup that never resolves better than a depth cut does, so it wins.
        match (&cut, sub.cut) {
            (None, found @ Some(_))
            | (Some(WiringOverflow::Growing { .. }), found @ Some(WiringOverflow::Cycle { .. })) => {
                cut = found
            }
            _ => {}
        }
        reachable.extend(sub.reachable);
        for mut sc in sub.causes {
            if let Some(variant) = &fieldless {
                below_fieldless_variant(cx, &mut sc, variant);
            }
            if let Some(hop) = &child_hop {
                // Prepend this node's hop so the stored sub-path is rooted at this node.
                sc.path.insert(0, ChainNode::<RealLeaf>::Hop(hop.clone()));
            }
            causes.push(sc);
        }
    }
    SubResult {
        causes,
        reachable,
        incomplete,
        cut,
    }
}

/// The fieldless variant that `step`, a dispatch walk's step, tries: a variant whose payload is
/// `Nil`. `None` for a variant with a payload, and for any other obligation.
fn fieldless_step_variant<'tcx>(
    tcx: TyCtxt<'tcx>,
    step: ty::PolyTraitClause<'tcx>,
) -> Option<String> {
    let (variant, payload) = dispatch_step_payload(tcx, step.skip_binder().self_ty())?;
    is_nil(tcx, payload).then_some(variant)
}

/// `cause`, a sub-cause below a dispatch step to the fieldless variant `variant`, with each hop's
/// empty lists written as the `Nil` payload, and the variant named on a leaf whose path ends in
/// `Nil`. The variant is a fact for a `help`, so the leaf that ends the sub-cause's path goes
/// without it: the merge of causes clears that leaf of such facts.
fn below_fieldless_variant(cx: RustcCx<'_, '_>, cause: &mut SubCause, variant: &str) {
    cx.name_fieldless_variant(&mut cause.leaf, variant);
    for node in &mut cause.path {
        if let ChainNode::<RealLeaf>::Hop(hop) = node {
            hop.write_empty_lists_as_nil();
        }
    }
}

/// Store `result` under `key` when it is complete (untainted by a cycle or depth cut), and return
/// it. An incomplete subtree is never cached, so a later reuse can never under-report a branch a
/// guard curtailed.
pub fn cache_if_complete(cache: &ResolveCache, key: NodeKey, result: SubResult) -> SubResult {
    if !result.incomplete {
        cache.insert(key, result.clone());
    }
    result
}

/// `result` with the dispatch hop of `erased` before each cause, when `erased` is a dispatch walk's
/// step whose cause is its own, such as its variant's associated type, rather than a child's.
pub fn with_own_dispatch_hop<'tcx>(
    tcx: TyCtxt<'tcx>,
    erased: ty::PolyTraitClause<'tcx>,
    mut result: SubResult,
) -> SubResult {
    if let Some(hop) = dispatch_step_hop(tcx, erased) {
        for cause in &mut result.causes {
            cause
                .path
                .insert(0, ChainNode::<RealLeaf>::Hop(hop.clone()));
        }
    }
    result
}
