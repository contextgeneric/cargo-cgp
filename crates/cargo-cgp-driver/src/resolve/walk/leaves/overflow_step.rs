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
    use cargo_cgp_walk::CanRenderTrait;
    use cargo_cgp_wiring_overflow::{OverflowStep, WiringOverflow};

    use crate::resolve::walk::CanJudgeObligation;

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

    /// The growing lookup a depth cut ends: the first obligation in `prefix` that a later one
    /// repeats for the same trait with other arguments, its `Self` type included, the later one
    /// being the first larger requirement, and the provider step just above it. The requirement is
    /// named by its trait and arguments when it grows in its arguments (`CanShow<Vec<u32>>`), and
    /// by its `Self` type when the `Self` type grows (`Vec<u32>`).
    pub fn growing_lookup(&self, prefix: &[Obligation]) -> WiringOverflow {
        let trait_of = |at: &Obligation| self.asked_parts(*at).trait_did;
        let larger = prefix.iter().enumerate().find_map(|(at, first)| {
            prefix[at + 1..]
                .iter()
                .position(|later| trait_of(later) == trait_of(first) && later != first)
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
}
