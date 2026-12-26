//! Deciding which argument a provider does not implement its trait for.

use cargo_cgp_facts::{
    CanNameTrait, CanReadComponentKey, CanRenderTy, HasDefIdType, HasTraitRefType, HasTyType,
};
use cgp::prelude::*;

use crate::{
    CanReadProviderSlot, HasProviderSlotType, OtherArgumentsFinder, OtherArgumentsFinderComponent,
    ProviderForOtherArguments, ProviderSlot,
};

/// Matching the impls that a provider has against a place that needs it.
///
/// A position counts the arguments of the provider trait from 0, which is the provider itself. It
/// counts a lifetime too, so the positions of the types need not follow each other.
#[cgp_component(ImplMatcher)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasProviderSlotType.ProviderSlot)]
pub trait CanMatchImpls {
    /// The impls of the slot's trait that are written for the struct, enum, or union of its
    /// provider, whatever arguments they give it. A provider of another kind has none.
    fn own_impls(&self, slot: &ProviderSlot) -> Vec<DefId>;

    /// The type arguments that the slot gives its trait after the provider, each with its position.
    /// The first is the context.
    fn slot_arguments(&self, slot: &ProviderSlot) -> Vec<(usize, Ty)>;

    /// Whether the impl `impl_did` takes `ty` at `position`, with any type for each of its own
    /// parameters. Neither its bounds nor its other arguments count, so each position is judged on
    /// its own. An associated type there takes the type that it stands for. It takes any type
    /// where a parameter decides it that `ty` does not settle, as in `Self::Value`.
    fn accepts(&self, impl_did: DefId, position: usize, ty: Ty) -> bool;

    /// What the impl `impl_did` takes at `position`, as [`CanRenderTy`] writes it, with `_` for
    /// each of the impl's own type parameters. An associated type reads as the type that it stands
    /// for. The whole argument reads as written when a parameter decides an associated type in it.
    fn written_argument(&self, impl_did: DefId, position: usize) -> String;

    /// The name that the trait `trait_did` gives its parameter at `position`.
    fn parameter_name(&self, trait_did: DefId, position: usize) -> String;
}

/// Finds the argument by judging each position over all the impls of the provider.
///
/// Postcondition: that of [`CanFindOtherArguments`](crate::CanFindOtherArguments). The arguments
/// that the impls take are in the order of the impls, each once.
#[cgp_impl(new JudgeEachArgument)]
#[uses(
    CanReadComponentKey,
    CanReadProviderSlot,
    CanMatchImpls,
    CanRenderTy,
    CanNameTrait
)]
#[use_type(HasTraitRefType.TraitRef, HasProviderSlotType.{open ProviderSlot})]
impl OtherArgumentsFinder {
    fn provider_for_other_arguments(&self, parent: TraitRef) -> Option<ProviderForOtherArguments> {
        let slot: ProviderSlot = self.provider_slot(parent)?;
        self.component_key_of(slot.provider_trait)?;
        let mut impls = self.own_impls(&slot);
        impls.retain(|&impl_did| self.accepts(impl_did, 0, slot.provider));
        if impls.is_empty() {
            return None;
        }

        // Exactly one argument that no impl accepts explains the mismatch.
        let arguments = self.slot_arguments(&slot);
        let mut rejected = arguments.iter().copied().filter(|&(position, ty)| {
            !impls
                .iter()
                .any(|&impl_did| self.accepts(impl_did, position, ty))
        });
        let (position, required) = rejected.next()?;
        if rejected.next().is_some() {
            return None;
        }

        let context_position = arguments.first().map(|&(position, _)| position);
        let param = (Some(position) != context_position)
            .then(|| self.parameter_name(slot.provider_trait, position));
        let mut provided: Vec<String> = Vec::new();
        for &impl_did in &impls {
            let written = self.written_argument(impl_did, position);
            if !provided.contains(&written) {
                provided.push(written);
            }
        }
        Some(ProviderForOtherArguments {
            provider: self.render_ty(slot.provider),
            provider_trait: self.trait_name(slot.provider_trait),
            param,
            provided,
            required: self.render_ty(required),
        })
    }
}
