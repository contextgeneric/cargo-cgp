//! Finding what the wiring of a context gives a dispatched payload to.

use cargo_cgp_bounds::{DispatchMismatchOwner, DispatchedOwner, HasDispatchedOwnerType};
use cargo_cgp_facts::{
    BoundParts, CanBuildObligation, CanFindConsumerTrait, CanFindOwnerImpl, CanReadBoundParts,
    CanReadImplObligations, CanReadProviderContext, CanReadTraitRef, CanRecognizeLocalType,
    CanRecognizeTableLookup, HasBoundPartsType, HasDefIdType, HasObligationType, HasTraitRefType,
};
use cgp::prelude::*;

/// The most impls that a search follows from `UseContext` to what the context wires: the consumer,
/// the delegation, a redirect, and the provider, with room for the hops of a namespace.
const MAX_HOPS: usize = 8;

/// Whether the impl behind `obligation` looks the next provider up in a table, as those of
/// `RedirectLookup` and `UseDelegate` do. Such a provider gives what the entry of the table gives,
/// and any other gives its associated types itself. `false` when no impl is for `obligation`.
#[cgp_fn(CanCheckPassing)]
#[uses(
    CanReadImplObligations,
    CanReadBoundParts,
    CanReadTraitRef,
    CanRecognizeTableLookup
)]
#[use_type(
    HasObligationType.Obligation,
    HasBoundPartsType.{open BoundParts},
)]
pub fn passes_on(&self, obligation: Obligation) -> bool {
    let bounds = self.impl_obligations(obligation).unwrap_or_default();
    bounds.into_iter().any(|bound| {
        let parts = self.bound_parts(self.trait_ref_of(bound));
        self.is_table_lookup(parts.trait_did)
    })
}

/// What the context's wiring reaches from `bound`, a bound of a provider trait on `UseContext`: the
/// provider that is wired, or the context itself where it implements the consumer trait, as a
/// payload does that is its own context. `None` when the search comes back to `bound`, and when it
/// reaches neither in [`MAX_HOPS`] impls.
///
/// Each hop goes to the first bound of the impl that asks for the provider trait or its consumer
/// trait and is another than the current one. The search passes what has no impl of its own: the
/// context's impl of the consumer trait by delegation, that delegation, and the table of an
/// aggregate provider. It also passes a provider of another crate that looks the next one up, such
/// as a redirect. It ends at any other provider, so it names a combinator, and not a provider that
/// the combinator holds.
///
/// Postcondition: the owner has an impl of the returned trait of its own. It is another type than
/// the context for the provider trait, and the context for the consumer trait.
///
/// Precondition: that of [`CanBuildObligation`].
#[cgp_fn(CanFindWiredOwner)]
#[uses(
    CanReadProviderContext,
    CanBuildObligation,
    CanReadBoundParts,
    CanReadTraitRef,
    CanReadImplObligations,
    CanFindConsumerTrait,
    CanRecognizeLocalType,
    CanFindOwnerImpl,
    CanCheckPassing
)]
#[use_type(
    HasDefIdType.DefId,
    HasObligationType.Obligation,
    HasTraitRefType.TraitRef,
    HasBoundPartsType.{open BoundParts},
    HasDispatchedOwnerType.{open DispatchedOwner},
)]
pub fn wired_owner(&self, bound: TraitRef) -> Option<DispatchedOwner> {
    let context = self.provider_context(bound)?;
    let start = self.obligation_of(bound);
    let mut current = start;
    let provider_trait = self.bound_parts(bound).trait_did;
    let consumer_trait = self.consumer_trait_of(provider_trait, None);
    let parts = |obligation: Obligation| self.bound_parts(self.trait_ref_of(obligation));
    let routes =
        |trait_did: DefId| trait_did == provider_trait || Some(trait_did) == consumer_trait;
    for _ in 0..MAX_HOPS {
        current = self
            .impl_obligations(current)?
            .into_iter()
            .find(|&next| next != current && routes(parts(next).trait_did))?;
        if current == start {
            return None;
        }
        let BoundParts { trait_did, owner } = parts(current);
        let kind = match (trait_did == provider_trait, owner == context) {
            (true, false) => DispatchMismatchOwner::Provider,
            (false, true) => DispatchMismatchOwner::PayloadImpl,
            // The context's own delegation, or a consumer trait of another type.
            _ => continue,
        };
        if self.owner_has_impl_of(trait_did, owner)
            && (self.is_local_type(owner) || !self.passes_on(current))
        {
            return Some(DispatchedOwner {
                owner,
                kind,
                trait_did,
            });
        }
    }
    None
}
