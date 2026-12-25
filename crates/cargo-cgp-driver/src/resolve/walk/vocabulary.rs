//! Which obligations the descent walks into, and which it drops as scaffolding.

use cgp::prelude::*;

/// What an obligation is to the walk.
#[cgp_module(CanJudgeObligation)]
#[use_type(
    HasObligationType.Obligation,
    HasTraitRefType.TraitRef,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasBoundPartsType.{open BoundParts},
)]
#[uses(
    CanReadTraitRef,
    CanReadBoundParts,
    CanReadComponentKey,
    CanReadProviderContext,
    CanReadDispatchWalk,
    CanRecognizeDataTrait,
    CanRecognizeTableLookup,
    CanRecognizeProviderCheck,
    CanRecognizeFieldAccess
)]
pub mod judge_obligation {
    use cargo_cgp_facts::{
        BoundParts, CanReadBoundParts, CanReadComponentKey, CanReadDispatchWalk,
        CanReadProviderContext, CanReadTraitRef, CanRecognizeDataTrait, HasBoundPartsType,
        HasDefIdType, HasObligationType, HasTraitRefType, HasTyType,
    };
    use cargo_cgp_walk::{
        CanRecognizeFieldAccess, CanRecognizeProviderCheck, CanRecognizeTableLookup,
    };

    /// The trait that `pred` asks for, and the type that it is on.
    pub fn asked_parts(&self, pred: Obligation) -> BoundParts {
        self.bound_parts(self.trait_ref_of(pred))
    }

    /// Whether `pred` is the check-trait scaffolding (`CanUseComponent` or `IsProviderFor`), which
    /// the walk resolves *around* rather than through. These sit beside the real
    /// consumer/provider-trait obligation in every generated blanket impl and carry only the
    /// delegation check (`CanUseComponent`) or a copy of the provider's `where` clause
    /// (`IsProviderFor`), both redundant with the real obligation the walk follows instead.
    /// Dropping them as dependencies keeps the resolution independent of `IsProviderFor`.
    pub fn is_workaround_plumbing(&self, pred: Obligation) -> bool {
        self.is_provider_check(self.asked_parts(pred).trait_did)
    }

    /// Whether the descent should walk *into* `pred`'s dependencies, rather than treat `pred` as a
    /// terminal leaf: a context-side obligation (`is_context_side`), or one of CGP's
    /// **extensible-data traits** (a cast, a builder or extractor operation), whose blanket impl
    /// leads to the presence-marker bound that names the field or variant at fault, or a step of a
    /// **dispatch walk**, whose variant's own bound (its payload's impl, or the inner provider's
    /// for the payload) holds the cause. It stops at everything else: an ordinary bound like
    /// `f64: Eq`, whose `Self` is a foreign type, is a leaf.
    pub fn is_descendable(&self, pred: Obligation, context: Ty) -> bool {
        let trait_did = self.asked_parts(pred).trait_did;
        self.is_context_side(pred, context)
            || self.is_data_trait(trait_did)
            || self.dispatch_walk_method(trait_did).is_some()
    }

    /// Whether `pred` belongs to the context's own wiring: any **provider trait** (a
    /// `ProvideFoo: Foo<App>` bound routes on to the provider's own real `where` bounds), the
    /// `DelegateComponent` table lookup, or any obligation on the context itself (its consumer,
    /// getter, and blanket traits). A foreign bound the walk does not descend is still followed
    /// into these dependencies of its blanket impl, since they reach the context, but not into a
    /// data trait's, which is about the foreign type itself.
    ///
    /// It deliberately does *not* cover `CanUseComponent`/`IsProviderFor`: the resolver reads a
    /// provider's bounds from the provider trait's own impl, not from the `IsProviderFor` marker's
    /// copy of them, so those obligations are dropped as workaround plumbing
    /// (`is_workaround_plumbing`) while the real provider-trait obligation beside them carries the
    /// cause.
    pub fn is_context_side(&self, pred: Obligation, context: Ty) -> bool {
        let asked = self.asked_parts(pred);
        asked.owner == context
            || self.is_table_lookup(asked.trait_did)
            || self.component_key_of(asked.trait_did).is_some()
    }

    /// Whether `pred` is a provider-trait obligation for a context other than `context`, such as a
    /// dispatch matcher called with the unit context. Such a step belongs to another context's
    /// wiring, so a non-context bound's blanket impl is not followed into it: that impl does not
    /// depend on the context the walk is resolving.
    pub fn is_other_context_provider(&self, pred: Obligation, context: Ty) -> bool {
        let provider_context = self.provider_context(self.trait_ref_of(pred));
        self.component_key_of(self.asked_parts(pred).trait_did)
            .is_some()
            && provider_context.is_some_and(|provider_context| provider_context != context)
    }

    /// Whether a trait predicate is a genuine CGP `HasField` bound: the missing-field leaf.
    pub fn is_has_field(&self, pred: Obligation) -> bool {
        self.is_field_access(self.asked_parts(pred).trait_did)
    }
}
