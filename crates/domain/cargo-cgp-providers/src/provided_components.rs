//! Deciding which other components a wired type is a provider of.

use cargo_cgp_facts::{
    CanNameTrait, CanReadComponentKey, CanRenderTy, HasDefIdType, HasTraitRefType, HasTyType,
};
use cgp::prelude::*;

use crate::{CanReadProviderSlot, HasProviderSlotType, ProvidedComponent, ProviderSlot};

/// How many components a `help` names at most.
const MAX_COMPONENTS: usize = 3;

/// Searching for the traits that a type provides.
#[cgp_component(ProvidedTraitFinder)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanFindProvidedTraits {
    /// Every trait of the program and its dependencies that takes one parameter, as the provider
    /// trait of a component without parameters takes the context. Ordinary traits are among them.
    fn traits_with_one_parameter(&self) -> Vec<DefId>;

    /// Whether the impls of the program and its dependencies satisfy `provider: Trait<context>`,
    /// for the trait `trait_did`. Lifetimes are left out of the answer, as
    /// [`CanCheckHolds`](cargo_cgp_facts::CanCheckHolds) leaves them out.
    ///
    /// Precondition: the one parameter of `trait_did` is a type.
    fn provides(&self, provider: Ty, trait_did: DefId, context: Ty) -> bool;
}

/// The other components that the type `parent` is on provides for the same context, as one that is
/// wired under the wrong key does.
///
/// Postcondition: each is a component without parameters, other than the one of `parent`, and is
/// confirmed for the context. At most three are named, in the order that the traits are listed.
/// None is named when `parent` has no context, and when it holds a type that is not known.
///
/// Precondition: that of [`CanRenderTy`].
#[cgp_fn(CanFindProvidedComponents)]
#[uses(
    CanReadProviderSlot,
    CanFindProvidedTraits,
    CanReadComponentKey,
    CanRenderTy,
    CanNameTrait
)]
#[use_type(
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProviderSlotType.{open ProviderSlot},
)]
pub fn provided_components(&self, parent: TraitRef) -> Vec<ProvidedComponent> {
    let Some(ProviderSlot {
        provider_trait,
        provider,
        context: Some(context),
        ..
    }) = self.provider_slot(parent)
    else {
        return Vec::new();
    };
    self.traits_with_one_parameter()
        .into_iter()
        .filter(|&trait_did| trait_did != provider_trait)
        .filter_map(|trait_did| {
            let key = self.component_key_of(trait_did)?;
            self.provides(provider, trait_did, context)
                .then(|| ProvidedComponent {
                    provider_trait: self.trait_name(trait_did),
                    component: self.render_ty(key),
                })
        })
        .take(MAX_COMPONENTS)
        .collect()
}
