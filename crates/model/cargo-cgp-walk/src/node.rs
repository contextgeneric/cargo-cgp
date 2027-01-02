//! Resolving one node of the dependency graph, memoized at every node.

use cgp::prelude::*;

/// Following an unmet obligation down to its causes.
#[cgp_module(CanWalk)]
#[use_type(
    HasObligationType.Obligation,
    HasTraitRefType.TraitRef,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasBoundPartsType.{open BoundParts},
    HasPartialReadType.{open PartialRead},
    HasLeafType.Leaf,
    HasChainTypes.{open ChainNode},
    HasFingerprintType.Fingerprint,
    HasNodeKeyType.NodeKey,
    HasSubResultType.{open SubCause, open SubResult},
    HasNodeStepType.{open NodeStep},
)]
#[uses(
    HasLeafType<Leaf: Clone + PartialEq>,
    HasDepthCap,
    CanKeepNode,
    CanFollowGrowth,
    CanJudgeObligation,
    CanMeasureObligation,
    CanNameCut,
    CanNameDispatchStep,
    CanEndPath,
    CanSelectChildren,
    CanEraseLifetimes,
    CanFingerprint,
    CanBuildNodeKey,
    CanRecognizeContext,
    CanRecognizeTypeError,
    CanLabelObligation,
    CanReadTraitRef,
    CanReadComponentKey,
    CanReadProviderContext,
    CanFindProviderTrait,
    CanReadPartial
)]
pub mod walk_nodes {
    use std::collections::HashSet;

    use cargo_cgp_cause::{ChainNode, HasChainTypes, HasLeafType};
    use cargo_cgp_facts::{
        BoundParts, CanFindProviderTrait, CanReadComponentKey, CanReadProviderContext,
        CanReadTraitRef, HasBoundPartsType, HasDefIdType, HasObligationType, HasTraitRefType,
        HasTyType,
    };
    use cargo_cgp_partial::{CanReadPartial, HasPartialReadType, PartialRead};
    use cargo_cgp_wiring_overflow::WiringOverflow;

    use crate::{
        CanBuildNodeKey, CanEndPath, CanEraseLifetimes, CanFingerprint, CanFollowGrowth,
        CanJudgeObligation, CanKeepNode, CanLabelObligation, CanMeasureObligation, CanNameCut,
        CanNameDispatchStep, CanRecognizeContext, CanRecognizeTypeError, CanSelectChildren,
        HasDepthCap, HasFingerprintType, HasNodeKeyType, HasNodeStepType, HasSubResultType,
        KnownLoops, MAX_SIZE, NodeStep, SubCause, SubResult, WalkEnd, first_round_causes,
    };

    /// Resolve the whole graph below `seed`, the requirement of `context` that a walk starts at.
    ///
    /// Where the result names a lookup that grows, it leaves out what the further rounds of that
    /// lookup only repeat ([`first_round_causes`]). The loops are all known here, and each route is
    /// whole.
    ///
    /// Precondition: that of `resolve_node`.
    pub fn resolve_seed(&self, seed: Obligation, context: Ty) -> SubResult {
        let mut loops = KnownLoops::default();
        let mut result = self.resolve_node(seed, None, context, &[], 0, &mut loops);
        if result.growing.is_some() {
            result.causes = first_round_causes(result.causes, |cause| {
                (!cause.recurs).then(|| (cause.required, loops.round_of(&cause.route)))
            });
        }
        result
    }

    /// Resolve one node of the dependency graph to its owned, node-rooted sub-causes, memoized in
    /// the context's cache. `pred` is the failing obligation, whose lifetimes the walk erases,
    /// `parent` the trait of the obligation directly above it (needed only to name the cause of a
    /// node that ends its path), `context` the root context, `prefix` the chain of ancestors above
    /// `pred` (for the cycle guard and the reuse disjointness check), and `depth` their number.
    /// `loops` has the loops that the walk has stopped in so far, to which this node adds. A
    /// `HasField`, or an obligation with no satisfying impl, or a foreign bound with nothing
    /// context-side to follow, is a terminal leaf, and an obligation with an impl can state a cause
    /// itself. Anything else descends into the unmet `where`-obligations of the impl that would
    /// satisfy it. Only complete (untainted) nodes that are neither are cached.
    ///
    /// Precondition: the lifetimes of `context` are erased. The error that the walk is for names a
    /// type, so the compiler has worked out its shortest paths, by which the steps and the causes
    /// are written.
    pub fn resolve_node(
        &self,
        pred: Obligation,
        parent: Option<TraitRef>,
        context: Ty,
        prefix: &[Obligation],
        depth: u32,
        loops: &mut KnownLoops<DefId>,
    ) -> SubResult {
        let erased = self.erase_lifetimes(pred);
        if let Some(stopped) = self.guard_cut(erased, parent, prefix, depth) {
            if let Some(end) = stopped.end.loop_end() {
                self.learn_loop(prefix, end, loops);
            }
            return stopped;
        }
        let context = self.rooted_context(erased, context);
        let key = self.node_key(erased, context);
        if let Some(cached) = self.reusable_cached(&key, prefix) {
            return cached;
        }

        // A lookup that goes on in two branches would double the walk at each step, whether it
        // grows or was given up. So once a guard has stopped in one, the walk goes through its loop
        // no third time in a later branch. A result that is kept already costs nothing, which is
        // why the cache is asked first.
        if let Some(end) = self.end_of_known_loop(prefix, erased, loops) {
            return SubResult::stopped_at_known_loop(end);
        }

        let self_fp = self.fingerprint(erased);
        let leaf_ref = self.trait_ref_of(erased);

        // An obligation holding a `{type error}` names a type an earlier error left unresolved.
        // Such a type unifies with anything, so walking into it can only invent causes or loops;
        // the earlier error is the cause, and the branch ends here with nothing to report. The
        // result remembers it, since an overflow above can follow from that error.
        if self.holds_type_error(erased) {
            return SubResult::at_type_error(self_fp);
        }

        // A `HasField` completes a path directly: a terminal leaf, not cached (its classification
        // can read its parent, which lies outside a leaf-rooted subtree, and it is cheap to
        // re-derive).
        if self.is_has_field(erased) {
            let result = self.terminal_result(erased, leaf_ref, parent, context, self_fp);
            return self.below_own_stage(erased, result);
        }

        match self.select_children(erased, parent, context, self_fp) {
            NodeStep::Terminal(result) => self.below_own_stage(erased, result),
            NodeStep::Complete(result) => {
                let result = self.with_own_dispatch_hop(erased, result);
                self.cache_if_complete(key, self.below_own_stage(erased, result))
            }
            NodeStep::DescendBeside(children, own) => {
                let own = self.with_own_dispatch_hop(erased, own);
                let mut result =
                    self.merge_children(erased, context, prefix, depth, children, loops);
                result.causes.extend(own.causes);
                result.reachable.extend(own.reachable);
                let result = self.below_own_stage(erased, result);
                self.cache_if_complete(key, self.with_nearest_routes(result, loops))
            }
            NodeStep::Descend(children) => {
                let result = self.merge_children(erased, context, prefix, depth, children, loops);
                let result = self.below_own_stage(erased, result);
                self.cache_if_complete(key, self.with_nearest_routes(result, loops))
            }
        }
    }

    /// The result of a node the walk must not enter: past the depth cap or [`MAX_SIZE`], an
    /// obligation already among its ancestors, or one that grows without an end.
    pub fn guard_cut(
        &self,
        erased: Obligation,
        parent: Option<TraitRef>,
        prefix: &[Obligation],
        depth: u32,
    ) -> Option<SubResult> {
        // The limits of the walk: its depth, and the size of a requirement that it can write out. A
        // long lookup that ends reaches them too, such as one that uses up a list. So a stop here
        // is a cut only with a sign that the lookup grows, and else says nothing of it. Neither
        // result is ever cached.
        if depth > self.depth_cap() || self.written_size(erased) > MAX_SIZE {
            return Some(if self.has_outgrown_a_step(prefix, erased) {
                SubResult::cut(self.growing_lookup(prefix))
            } else {
                SubResult::given_up()
            });
        }

        // Cycle guard: if this exact obligation already appears among its own ancestors, the wiring
        // loops (a `UseContext` cycle routes `Ctx: CanUseComponent<C>` straight back to itself), so
        // this branch carries no new root cause, so stop rather than descend the loop. Regions are
        // erased so a loop that only differs by lifetime is still seen. The cut is the end of
        // this result, and each ancestor takes that end over, so none whose result depended on the
        // cut is cached.
        if prefix
            .iter()
            .any(|ancestor| self.erase_lifetimes(*ancestor) == erased)
        {
            return Some(SubResult::cut(WiringOverflow::Cycle {
                closing: parent.and_then(|parent| {
                    let grandparent = prefix.len().checked_sub(2).map(|at| prefix[at]);
                    self.provider_step(grandparent, parent, erased)
                }),
            }));
        }

        // Growth guard: a lookup that holds its own earlier steps, and that doubles or on which the
        // compiler itself gives up, is cut after a few rounds, and not at the depth cap, since each
        // round costs a search to that limit.
        if self.grows_without_end(prefix, erased) {
            return Some(SubResult::cut(self.growing_lookup(prefix)));
        }
        None
    }

    /// The context a node is about, given the `context` above it.
    ///
    /// Cross-context handoff: a consumer obligation whose `Self` is a *different* context is the
    /// cross-context dependency shape: one context's wiring depends on a concrete other context.
    /// Re-root the subtree at that context, so its nodes are labeled and classified against the
    /// context they are actually about: a consumer node reads `for context Inner` (not a plain
    /// foreign bound), its delegation-routing hop is recognized as routing and dropped, and its
    /// getter leaf decodes to a missing field rather than an opaque bound. Re-rooting also keys
    /// this node identically to that context's own walk, so the two share the cache. This only
    /// fires cross-context; in single-context wiring every consumer obligation is already on the
    /// root context.
    ///
    /// Partial value's target: a partial value forwards every component to its target, the struct
    /// or enum it builds or matches. A consumer call on a builder therefore looks its provider up
    /// in the target's wiring. The lookup yields a provider-trait obligation on the target, with
    /// the partial value as its context (`is_forwarded_to_target`). Re-rooting that obligation at
    /// the target makes the target's missing entry read as missing wiring on the target. Without
    /// it, the target reads as "not a provider".
    pub fn rooted_context(&self, erased: Obligation, context: Ty) -> Ty {
        let asked = self.asked_parts(erased);
        if asked.owner != context
            && ((self.can_be_context(asked.owner)
                && self.provider_trait_of(asked.trait_did).is_some())
                || self.is_forwarded_to_target(erased, context))
        {
            asked.owner
        } else {
            context
        }
    }

    /// Whether `erased` is the provider-trait obligation that a partial value's forwarding yields.
    /// Its trait is then a provider trait, with `context` as its context and the target of
    /// `context`, a partial value, as its `Self`.
    ///
    /// Postcondition: `true` only when `read_partial(context)` reads a partial value whose target
    /// is `erased`'s `Self`, and `erased` asks that provider to serve `context`.
    pub fn is_forwarded_to_target(&self, erased: Obligation, context: Ty) -> bool {
        let asked = self.asked_parts(erased);
        self.component_key_of(asked.trait_did).is_some()
            && self.provider_context(self.trait_ref_of(erased)) == Some(context)
            && self
                .read_partial(context)
                .is_some_and(|partial| partial.target == asked.owner)
    }

    /// The cached result for `key`, when it may be reused under these ancestors.
    ///
    /// Interior-cache consult. Only complete nodes whose causes do not depend on their parent are
    /// ever stored, so this hits only a fully-explored subtree; reuse it only when no current
    /// ancestor lies inside it, since otherwise splicing it would keep a branch a fresh walk's
    /// cycle guard would cut here.
    pub fn reusable_cached(&self, key: &NodeKey, prefix: &[Obligation]) -> Option<SubResult> {
        let cached = self.kept_node(key)?;
        let reusable = prefix.iter().all(|ancestor| {
            let ancestor = self.fingerprint(self.erase_lifetimes(*ancestor));
            !cached.reachable.contains(&ancestor)
        });
        reusable.then_some(cached)
    }

    /// Merge the children's subtrees, prepending this node's hop to each sub-path.
    pub fn merge_children(
        &self,
        erased: Obligation,
        context: Ty,
        prefix: &[Obligation],
        depth: u32,
        children: Vec<Obligation>,
        loops: &mut KnownLoops<DefId>,
    ) -> SubResult {
        let leaf_ref = self.trait_ref_of(erased);
        let node_hop = self.label_obligation(erased, context);
        let child_prefix: Vec<_> = prefix
            .iter()
            .copied()
            .chain(std::iter::once(erased))
            .collect();
        let mut causes: Vec<SubCause> = Vec::new();
        let mut reachable: HashSet<Fingerprint> = HashSet::from([self.fingerprint(erased)]);
        let mut end = WalkEnd::Complete;
        let mut growing = None;
        let mut unresolved = false;
        for child in children {
            // A dispatch walk's step has no hop of its own: it names the variant only for the child
            // that is the variant's own bound.
            let step_hop = node_hop
                .is_none()
                .then(|| self.dispatch_hop(erased, child))
                .flatten();
            // A fieldless variant's payload is `Nil`, which the hops below its step name as such.
            let fieldless = step_hop
                .as_ref()
                .and_then(|_| self.fieldless_step_variant(erased));
            let child_hop = node_hop.clone().or(step_hop);
            let sub = self.resolve_node(
                child,
                Some(leaf_ref),
                context,
                &child_prefix,
                depth + 1,
                loops,
            );
            end = end.joined_with(sub.end);
            growing = growing.or(sub.growing);
            unresolved |= sub.unresolved;
            reachable.extend(sub.reachable);
            for mut sc in sub.causes {
                if let Some(variant) = &fieldless {
                    self.below_fieldless_variant(&mut sc, variant);
                }
                if let Some(hop) = &child_hop {
                    // Prepend this node's hop so the stored sub-path is rooted at this node.
                    sc.path.insert(0, ChainNode::Hop(hop.clone()));
                }
                causes.push(sc);
            }
        }
        SubResult {
            causes,
            reachable,
            end,
            growing,
            unresolved,
        }
    }

    /// `result`, found at `erased` or below it, with the stage of `erased` at the start of the
    /// route to each cause.
    ///
    /// Precondition: the routes start below `erased`, so each node adds its stage once.
    pub fn below_own_stage(&self, erased: Obligation, mut result: SubResult) -> SubResult {
        if result.causes.is_empty() {
            return result;
        }
        let stage = self.stage_of(erased);
        for cause in &mut result.causes {
            cause.route.insert(0, stage);
        }
        result
    }

    /// `result` with the shortest route alone to each cause, where a lookup below goes on until the
    /// walk stops, and the causes in the order that they had. A provider of such a lookup is asked
    /// again at every step, so what it lacks would come back at each of them. Any other
    /// result is left as it is, since two routes to a cause are then two places that need it.
    ///
    /// A cause whose routes end in several rounds of the `loops` that grow recurs from then on.
    pub fn with_nearest_routes(
        &self,
        mut result: SubResult,
        loops: &KnownLoops<DefId>,
    ) -> SubResult {
        if result.end.loop_end().is_none() && result.growing.is_none() {
            return result;
        }
        let mut causes = std::mem::take(&mut result.causes);
        let recurring: Vec<bool> = causes
            .iter()
            .map(|cause| {
                let round = loops.round_of(&cause.route);
                let mut same = causes.iter().filter(|other| other.leaf == cause.leaf);
                same.any(|other| other.recurs || loops.round_of(&other.route) != round)
            })
            .collect();
        for (cause, recurs) in std::iter::zip(&mut causes, recurring) {
            cause.recurs = recurs;
        }
        let is_nearest = |at: usize, cause: &SubCause| {
            causes.iter().enumerate().all(|(other_at, other)| {
                other.leaf != cause.leaf || (cause.path.len(), at) <= (other.path.len(), other_at)
            })
        };
        result.causes = causes
            .iter()
            .enumerate()
            .filter(|(at, cause)| is_nearest(*at, cause))
            .map(|(_, cause)| cause.clone())
            .collect();
        result
    }

    /// Store `result` under `key` when it is complete (untainted by a guard's cut), and
    /// return it. An incomplete subtree is never cached, so a later reuse can never under-report a
    /// branch a guard curtailed.
    pub fn cache_if_complete(&self, key: NodeKey, result: SubResult) -> SubResult {
        if result.end == WalkEnd::Complete {
            self.keep_node(key, result.clone());
        }
        result
    }
}
