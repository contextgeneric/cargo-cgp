//! Choosing what a node of the dependency graph descends into, or the result it ends in.

use cgp::prelude::*;

/// What a node does after its guards, over the context's types.
#[cgp_module(HasNodeStepType)]
#[use_type(
    HasObligationType.Obligation,
    HasLeafType.Leaf,
    HasChainTypes.ChainNode,
    HasFingerprintType.Fingerprint,
    HasSubResultType.{open SubResult},
)]
pub mod node_step_types {
    use cargo_cgp_cause::{HasChainTypes, HasLeafType};
    use cargo_cgp_facts::HasObligationType;

    use crate::{HasFingerprintType, HasSubResultType, SubResult};

    /// What a node does after its guards.
    #[derive(Debug, Clone)]
    pub enum NodeStep {
        /// It ends in a leaf, which is not cached: its classification can read its parent, which
        /// lies outside a leaf-rooted subtree. The leaf is a terminal bound, or a cause that a
        /// bound with an impl states itself.
        Terminal(SubResult),
        /// It matched an impl and ends here, a complete non-terminal the cache may store.
        Complete(SubResult),
        /// It descends into these unmet obligations.
        Descend(Vec<Obligation>),
        /// It descends into these unmet obligations, and has a cause of its own beside theirs.
        DescendBeside(Vec<Obligation>, SubResult),
    }
}

/// Choosing what a node does after its guards.
#[cgp_module(CanSelectChildren)]
#[use_type(
    HasObligationType.Obligation,
    HasTraitRefType.TraitRef,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasBoundPartsType.{open BoundParts},
    HasProjectionMismatchType.{open ProjectionMismatch},
    HasLeafType.Leaf,
    HasChainTypes.{open ChainNode},
    HasFingerprintType.Fingerprint,
    HasSubResultType.{open SubResult},
    HasNodeStepType.{open NodeStep},
)]
#[uses(
    CanJudgeObligation,
    CanReadDispatchWalk,
    CanReadDispatchStep,
    CanFindMissingWiring,
    CanEndPath,
    CanReadTraitRef,
    CanReadImplObligations,
    CanCheckHolds,
    CanCheckOverflow,
    CanRecognizeDataTrait,
    CanNameDataDerive,
    CanCheckDerive,
    CanReadMisdirectedImpl,
    CanFindProjectionMismatch,
    CanRecognizeNamespace,
    CanRecognizeFieldAccess,
    CanFindFieldRead,
    CanRecognizeFieldHolder,
    CanRecognizeImplSubject,
    CanFindOwnCause,
    CanExplainFailedCheck
)]
pub mod select_node_children {
    use cargo_cgp_cause::{ChainNode, HasChainTypes, HasLeafType};
    use cargo_cgp_facts::{
        BoundParts, CanCheckDerive, CanCheckHolds, CanNameDataDerive, CanReadDispatchStep,
        CanReadDispatchWalk, CanReadImplObligations, CanReadTraitRef, CanRecognizeDataTrait,
        CanRecognizeNamespace, HasBoundPartsType, HasDefIdType, HasObligationType,
        HasProjectionMismatchType, HasTraitRefType, HasTyType, ProjectionMismatch,
    };
    use cargo_cgp_leaf_case::{CanExplainFailedCheck, CanFindOwnCause};

    use crate::{
        CanCheckOverflow, CanEndPath, CanFindFieldRead, CanFindMissingWiring,
        CanFindProjectionMismatch, CanJudgeObligation, CanReadMisdirectedImpl,
        CanRecognizeFieldAccess, CanRecognizeFieldHolder, CanRecognizeImplSubject,
        HasFingerprintType, HasNodeStepType, HasSubResultType, NodeStep, SubResult,
    };

    /// Choose what the node `erased` does: the context-wiring leaf, a misdirected provider's own
    /// needs, or the unmet `where`-obligations of the impl that would satisfy it. An associated
    /// type that this impl requires to be another one than it is comes beside those obligations.
    ///
    /// An unmet `DelegateComponent` on the **context** is the missing-wiring leaf, whatever impl
    /// nominally matches it. Normally none does and the no-impl terminal catches it, but a context
    /// that joins a namespace carries a blanket `DelegateComponent<__Key__>` forwarding that
    /// unifies with *every* key, so the descent would follow it into the namespace's own lookup
    /// machinery (`ConcatPath`, `Sized` on the unresolved key) and bottom out on plumbing instead.
    /// Descending can never find anything better: had the context wired this key the obligation
    /// would hold and be pruned before becoming a node at all, so reaching here means the entry is
    /// simply absent, which is the cause to report. The one exception is an entry that *delegates*
    /// the key to another table (`Key -> Table`): the context does carry it, and the failure is
    /// that table's lookup, so the walk descends there instead of blaming the context.
    ///
    /// A look-up on the context whose answer is open ends without a cause. A key of the table that
    /// does not resolve is an error type, which can stand for any key. The solver then finds two
    /// entries for a key that the context does wire. The walk still reaches the provider of that
    /// key, since the bound beside the look-up names it
    /// ([`impl_obligations`](CanReadImplObligations::impl_obligations)).
    ///
    /// A provider whose `#[cgp_impl]` header names the consumer trait has no provider-trait impl,
    /// so the obligation would end at "not a provider", a consequence of the header `[CGP-E032]`
    /// already reports. That impl still states what the provider needs from the context, and a need
    /// that fails is a separate mistake that outlives the header fix, so the walk descends into it.
    ///
    /// The walk skips an impl that the obligation's `Self` can never use. Such an impl's unmet
    /// clause asks `Self` for a data trait whose derive cannot apply to it
    /// (`needs_underivable_data_trait`). The obligation then ends as the leaf, or with no cause at
    /// the walk's root. A data operation's obligation keeps its impl.
    pub fn select_children(
        &self,
        erased: Obligation,
        parent: Option<TraitRef>,
        context: Ty,
        self_fp: Fingerprint,
    ) -> NodeStep {
        let leaf_ref = self.trait_ref_of(erased);
        let asked = self.asked_parts(erased);

        let mut delegated = Vec::new();
        if let Some(missing) = self.missing_context_wiring(erased, context) {
            delegated = self.delegated_table_lookups(erased, context);
            if delegated.is_empty() {
                if self.overflows(missing) {
                    return NodeStep::Complete(SubResult::empty(self_fp));
                }
                return NodeStep::Terminal(self.terminal_result(
                    missing,
                    self.trait_ref_of(missing),
                    parent,
                    context,
                    self_fp,
                ));
            }
        }

        let descendable = self.is_descendable(erased, context);

        let forwards_key = !delegated.is_empty();
        let mut misdirected: Vec<Obligation> = Vec::new();
        if !forwards_key && let Some(obligations) = self.misdirected_obligations(erased) {
            let failing: Vec<_> = obligations
                .into_iter()
                .filter(|nested| !self.holds(*nested))
                .collect();
            misdirected = self.unmet_clauses(&failing);
            if misdirected.is_empty()
                && let Some(mismatch) = self.misdirected_mismatch(erased)
            {
                return NodeStep::Complete(
                    self.projection_result(erased, leaf_ref, context, mismatch, self_fp),
                );
            }
        }

        let is_misdirected = !misdirected.is_empty();
        let Some(children) = (if is_misdirected {
            Some(misdirected)
        } else if forwards_key {
            Some(delegated)
        } else {
            self.impl_obligations(erased)
        }) else {
            // No impl satisfies `pred` at all: `pred` is itself the terminal root-cause bound.
            return NodeStep::Terminal(
                self.terminal_result(erased, leaf_ref, parent, context, self_fp),
            );
        };

        let failing: Vec<_> = children
            .into_iter()
            .filter(|nested| !self.holds(*nested))
            .collect();
        // A bare owned `#[implicit]` read of a non-`Copy` field states its cause at `CopyField`'s
        // impl.
        if let Some(leaf) = self.own_cause(leaf_ref, parent, &failing) {
            return NodeStep::Terminal(self.cause_result(erased, context, leaf, self_fp));
        }
        // An impl the obligation's `Self` can never use. At the walk's root, the seed is itself the
        // cause. rustc's diagnostic already names it with its helps, so the walk finds nothing.
        // Below the root, the obligation is the leaf. A data operation keeps its own impl, because
        // its data traits name what the value lacks.
        if !self.is_data_trait(asked.trait_did)
            && self.needs_underivable_data_trait(asked.owner, &failing)
        {
            return match parent {
                None => NodeStep::Complete(SubResult::empty(self_fp)),
                Some(_) => NodeStep::Terminal(
                    self.terminal_result(erased, leaf_ref, parent, context, self_fp),
                ),
            };
        }
        let unmet = self.unmet_clauses(&failing);

        if !descendable {
            self.followable_children(erased, parent, context, self_fp, unmet)
        } else if unmet.is_empty() {
            NodeStep::Complete(self.result_without_unmet_clause(erased, context, &failing, self_fp))
        } else {
            // The same impl can require an associated type to be another one than it is. That is a
            // mistake of its own, which the unmet clauses do not lead to. The table that an entry
            // forwards its key to is no impl that requires one.
            let mismatch = if is_misdirected {
                self.misdirected_mismatch(erased)
            } else if forwards_key {
                None
            } else {
                self.projection_mismatch(erased)
            };
            match mismatch {
                Some(mismatch) => NodeStep::DescendBeside(
                    unmet,
                    self.projection_result(erased, leaf_ref, context, mismatch, self_fp),
                ),
                None => NodeStep::Descend(unmet),
            }
        }
    }

    /// Whether one of the matched impl's `failing` clauses asks `self_ty` for a data trait whose
    /// derive cannot apply to `self_ty`, such as `HasExtractorRef` on a struct or `HasBuilder` on
    /// an enum. `self_ty` can then never use the impl. A struct payload, for example, can never use
    /// a `#[cgp_auto_dispatch]` trait's blanket impl for enums. The caller then ends the obligation
    /// instead of blaming the data traits.
    ///
    /// Postcondition: `true` only when some clause in `failing` has `self_ty` as its `Self`, its
    /// trait comes from a data derive, and `derive_applies` is false for that derive and `self_ty`.
    pub fn needs_underivable_data_trait(&self, self_ty: Ty, failing: &[Obligation]) -> bool {
        failing.iter().any(|clause| {
            let asked = self.asked_parts(*clause);
            asked.owner == self_ty
                && self
                    .data_derive(asked.trait_did)
                    .is_some_and(|derive| !self.derive_applies(self_ty, derive))
        })
    }

    /// `failing` without the check-trait scaffolding, wherever it appears as a dependency: the
    /// generated blanket impls carry a `CanUseComponent`/`IsProviderFor` bound *beside* the real
    /// consumer or provider-trait obligation, and only the latter is walked, since the
    /// `IsProviderFor` bound just re-states the provider's `where` clause, which the real provider
    /// impl already carries.
    ///
    /// A clause that changes a field is taken as the read of it where the type does not give the
    /// field either (`change_or_read`). A clause that reads the same field beside it is then left
    /// out.
    pub fn unmet_clauses(&self, failing: &[Obligation]) -> Vec<Obligation> {
        let mut unmet = Vec::new();
        for &nested in failing {
            let nested = self.change_or_read(nested);
            if !self.is_workaround_plumbing(nested) && !unmet.contains(&nested) {
                unmet.push(nested);
            }
        }
        unmet
    }

    /// What the walk takes `failing` for, a clause that does not hold.
    ///
    /// `HasFieldMut` has a blanket impl for each type with `DerefMut`. Below it, a type that lacks
    /// the field would seem to lack `DerefMut`, which is the cause only for a type that gives the
    /// field through `Deref`.
    ///
    /// Postcondition: the read of the field, when `failing` changes one and the read does not hold.
    /// Otherwise `failing` itself.
    pub fn change_or_read(&self, failing: Obligation) -> Obligation {
        self.field_read(failing)
            .filter(|read| !self.holds(*read))
            .unwrap_or(failing)
    }

    /// What a node that is not descendable does with its `unmet` clauses: it follows all or some of
    /// them, or ends as a terminal leaf.
    ///
    /// All of them are followed where the impl names the form of the type, as the one for `Json<T>`
    /// does (`is_met_by_impl_for_type`). It says what such a type needs, so what it lacks is the
    /// cause, and so is an associated type that the impl requires to be another one than it is. An
    /// entry of a namespace says nothing of the kind: it is an impl for its key, and a look-up that
    /// fails there lacks an entry.
    ///
    /// A blanket impl takes any type, and `std` has some that only happen to match, as
    /// `impl<F: FnPtr> Eq for F` does for `f64: Eq`. There the bound itself is normally the cause.
    /// Only these clauses of a blanket impl are followed:
    ///
    /// - a CGP getter or blanket trait on a non-context type whose blanket impl depends on the
    ///   *context*, so the real cause surfaces and de-duplicates;
    /// - a field that the type itself should have, as the getter `Request: HasUser` reads one, and
    ///   the type of such a field (`own_field_mismatch`). `HasField` is CGP's own trait, so no impl
    ///   of `std` leads there;
    /// - a same-trait recursion over a type-level list, as a record's
    ///   `Cons<..>: HandleMapEntry<..>` whose tail is another `Cons<.., Nil>: …`;
    /// - the first step of a dispatch walk, which leads an enum of extensible data to the variant
    ///   whose payload lacks the trait.
    ///
    /// A foreign `f64: FnPtr` step is none of these, so the bound stays the leaf, and so is a
    /// blanket impl that only reaches another context's provider: a dispatch payload missing its
    /// own impl of the dispatched trait is the cause, not the enum-matching blanket its type cannot
    /// use.
    pub fn followable_children(
        &self,
        erased: Obligation,
        parent: Option<TraitRef>,
        context: Ty,
        self_fp: Fingerprint,
        unmet: Vec<Obligation>,
    ) -> NodeStep {
        let BoundParts {
            trait_did: this_trait,
            owner,
        } = self.asked_parts(erased);
        let for_type = !self.is_namespace(this_trait) && self.is_met_by_impl_for_type(erased);
        let has_fields = self.can_have_fields(owner);
        let followable: Vec<_> = unmet
            .into_iter()
            .filter(|nested| {
                for_type
                    || self.asked_parts(*nested).trait_did == this_trait
                    || self.is_step_at_variant(*nested)
                    || (has_fields
                        && self.is_has_field(*nested)
                        && self.asked_parts(*nested).owner == owner)
                    || (self.is_context_side(*nested, context)
                        && !self.is_other_context_provider(*nested, context))
            })
            .collect();
        let leaf_ref = self.trait_ref_of(erased);
        let mismatch = if for_type {
            self.projection_mismatch(erased)
        } else {
            self.own_field_mismatch(erased)
        }
        .map(|mismatch| self.projection_result(erased, leaf_ref, context, mismatch, self_fp));
        match (followable.is_empty(), mismatch) {
            (true, None) => {
                NodeStep::Terminal(self.terminal_result(erased, leaf_ref, parent, context, self_fp))
            }
            (true, Some(result)) => NodeStep::Complete(result),
            (false, None) => NodeStep::Descend(followable),
            (false, Some(result)) => NodeStep::DescendBeside(followable, result),
        }
    }

    /// The field of the type of `erased` that the impl for it requires to be of another type than
    /// it is. An associated type that is no field of that type is none, and stays with the bound.
    pub fn own_field_mismatch(&self, erased: Obligation) -> Option<ProjectionMismatch> {
        let owner = self.asked_parts(erased).owner;
        let mismatch = self.projection_mismatch(erased)?;
        (self.is_field_access(mismatch.trait_did)
            && mismatch.owner == owner
            && self.can_have_fields(owner))
        .then_some(mismatch)
    }

    /// Whether `pred` is a step of a dispatch walk at a variant that is known. The variants are not
    /// known for an enum without the data derive, whose list of variants does not resolve.
    pub fn is_step_at_variant(&self, pred: Obligation) -> bool {
        let asked = self.asked_parts(pred);
        self.dispatch_walk_method(asked.trait_did).is_some()
            && self.dispatch_step_payload(asked.owner).is_some()
    }

    /// The result of a node that matched an impl whose trait clauses left nothing to walk.
    /// `failing` is every clause that does not hold, all of them scaffolding.
    pub fn result_without_unmet_clause(
        &self,
        erased: Obligation,
        context: Ty,
        failing: &[Obligation],
        self_fp: Fingerprint,
    ) -> SubResult {
        // Only scaffolding fails: the context's own `IsProviderFor` beside its delegate, which a
        // hand-written `DelegateComponent` impl leaves out.
        if let Some(leaf) = self.failed_check_cause(failing, context) {
            return self.cause_result(erased, context, leaf, self_fp);
        }
        // Matched an impl, yet every trait-clause `where`-obligation holds: the fault is a
        // projection the trait-clause walk cannot see: a `HasField::Value` mismatch (a field
        // present with the wrong type), or any other associated type the owner supplies differently
        // from what the impl requires (a CGP abstract type, typically). Either way the node matched
        // an impl, so it is a complete non-terminal and is cached.
        let leaf_ref = self.trait_ref_of(erased);
        match self.projection_mismatch(erased) {
            Some(mismatch) => self.projection_result(erased, leaf_ref, context, mismatch, self_fp),
            None => SubResult::empty(self_fp),
        }
    }
}
