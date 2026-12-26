//! Naming why a walk was cut: the provider step and the lookup that grows.

use cgp::prelude::*;

/// Naming why a walk was cut.
#[cgp_module(CanNameCut)]
#[use_type(
    HasObligationType.Obligation,
    HasTraitRefType.TraitRef,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasBoundPartsType.{open BoundParts},
)]
#[uses(
    CanJudgeObligation,
    CanReadTraitRef,
    CanReadBoundParts,
    CanReadComponentKey,
    CanReadProviderContext,
    CanRecognizeRedirect,
    CanPrintTy,
    CanRenderTrait
)]
pub mod name_cut {
    use cargo_cgp_facts::{
        BoundParts, CanPrintTy, CanReadBoundParts, CanReadComponentKey, CanReadProviderContext,
        CanReadTraitRef, CanRecognizeRedirect, HasBoundPartsType, HasDefIdType, HasObligationType,
        HasTraitRefType, HasTyType,
    };
    use cargo_cgp_wiring_overflow::{OverflowStep, WiringOverflow};

    use crate::{CanJudgeObligation, CanRenderTrait, repeating_tail};

    /// The provider step `parent` that requires `required`, when `parent` is the provider-trait
    /// obligation of a provider a wiring entry chose (not the context's delegation routing, whose
    /// `Self` is the context). `grandparent` is the obligation above `parent`: the entry's routing,
    /// on the context for a direct entry or on a `RedirectLookup` for an `open` or namespace entry.
    /// A provider a higher-order provider holds inside it, such as a dispatcher's inner
    /// `UseContext`, is below another provider instead, and no entry names it. The context is the
    /// provider trait's own context argument, since `required` can be on another type: a lookup
    /// that grows in the type the consumer trait is required of.
    pub fn provider_step(
        &self,
        grandparent: Option<Obligation>,
        parent: TraitRef,
        required: Obligation,
    ) -> Option<OverflowStep> {
        let provider = self.bound_parts(parent);
        self.component_key_of(provider.trait_did)?;
        let context = self.provider_context(parent)?;
        if provider.owner == context {
            return None;
        }
        let routing = self.asked_parts(grandparent?);
        let chosen_by_entry = routing.trait_did == provider.trait_did
            && (routing.owner == context || self.is_redirect(routing.owner));
        if !chosen_by_entry {
            return None;
        }
        Some(OverflowStep {
            provider: self.print_ty(provider.owner),
            provider_trait: self.render_trait(parent, 2),
            context: self.print_ty(context),
            requires: self.render_trait(self.trait_ref_of(required), 1),
            required_of: self.print_ty(self.asked_parts(required).owner),
        })
    }

    /// The growing lookup that a guard's cut ends: the first obligation in `prefix`, from the start
    /// of the loop, that a later one repeats for the same trait with other arguments, its `Self`
    /// type included. The later one is the first larger requirement, and the step is that of the
    /// provider just above it. The requirement is named by its trait and arguments when it grows in
    /// its arguments (`CanShow<Vec<u32>>`), and by its `Self` type when the `Self` type grows
    /// (`Vec<u32>`).
    ///
    /// The loop is the end of `prefix` that goes through the same traits and providers round after
    /// round. What stands above it only leads to it, such as the provider of another type that
    /// requires the first one that grows. Without two whole rounds, the search starts at the seed.
    pub fn growing_lookup(&self, prefix: &[Obligation]) -> WiringOverflow {
        let trait_of = |at: &Obligation| self.asked_parts(*at).trait_did;
        let stages: Vec<_> = prefix.iter().map(|at| self.loop_stage(*at)).collect();
        let start = repeating_tail(&stages).unwrap_or(0);
        let larger = (start..prefix.len()).find_map(|at| {
            let first = prefix[at];
            // The entry of the context leads from the provider trait on the context to the same one
            // on the provider, which is no growth.
            if self.is_routing(first) {
                return None;
            }
            prefix[at + 1..]
                .iter()
                .position(|later| trait_of(later) == trait_of(&first) && *later != first)
                .map(|offset| (at, at + 1 + offset))
        });
        let Some((first, larger)) = larger else {
            return WiringOverflow::Growing {
                larger: None,
                growing: None,
            };
        };
        let larger_on = self.asked_parts(prefix[larger]).owner;
        let grows_in_self = larger_on != self.asked_parts(prefix[first]).owner;
        WiringOverflow::Growing {
            larger: Some(if grows_in_self {
                self.print_ty(larger_on)
            } else {
                self.render_trait(self.trait_ref_of(prefix[larger]), 1)
            }),
            growing: prefix[..larger].split_last().and_then(|(parent, above)| {
                self.provider_step(
                    above.last().copied(),
                    self.trait_ref_of(*parent),
                    prefix[larger],
                )
            }),
        }
    }

    /// What tells the obligation `at` from the others of one round of a loop: its trait, and the
    /// provider when it is on one. The arguments are left out, since they grow, and so is a type
    /// that is no provider.
    pub fn loop_stage(&self, at: Obligation) -> (DefId, Option<Ty>) {
        let asked = self.asked_parts(at);
        let on_provider = self.component_key_of(asked.trait_did).is_some() && !self.is_routing(at);
        (asked.trait_did, on_provider.then_some(asked.owner))
    }

    /// Whether `at` asks for a provider trait on the way to the provider: of the context itself, or
    /// of a redirect to another key.
    pub fn is_routing(&self, at: Obligation) -> bool {
        let asked = self.asked_parts(at);
        self.component_key_of(asked.trait_did).is_some()
            && (self.provider_context(self.trait_ref_of(at)) == Some(asked.owner)
                || self.is_redirect(asked.owner))
    }
}
