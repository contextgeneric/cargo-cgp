//! Finding what the wiring of a context gives a dispatched payload to.

use cargo_cgp_bounds::{DispatchMismatchOwner, DispatchedOwner, HasDispatchedOwnerType};
use cargo_cgp_facts::{
    CanFindConsumerTrait, CanFindOwnerImpl, CanReadImplObligations, CanReadTraitRef,
    CanRecognizeLocalType, HasDefIdType, HasObligationType, HasTraitRefType, HasTyType,
};
use cgp::prelude::*;

use crate::{BoundParts, CanReadBoundParts, HasBoundPartsType};

/// The most impls that a search follows from `UseContext` to what the context wires: the consumer,
/// the delegation, a redirect, and the provider, with room for the hops of a namespace.
const MAX_HOPS: usize = 8;

/// Reading a bound on a provider as the start of a search in the wiring.
#[cgp_component(ProviderBoundReader)]
#[use_type(HasTraitRefType.TraitRef, HasObligationType.Obligation, HasTyType.Ty)]
pub trait CanReadProviderBound {
    /// The obligation that `bound` is, with its lifetimes erased, and the context that it asks the
    /// provider to serve: the first type argument of its trait after the provider. `None` when the
    /// trait takes no type, and so has no context.
    ///
    /// Precondition: `bound` holds no lifetime that a `for<'a>` around it introduces.
    fn provider_bound(&self, bound: TraitRef) -> Option<(Obligation, Ty)>;
}

/// What the context's wiring reaches from `bound`, a bound of a provider trait on `UseContext`: a
/// provider that the program defines, or the context itself where it implements the consumer trait,
/// as a payload does that is its own context. `None` when the search reaches neither in
/// [`MAX_HOPS`] impls.
///
/// Each hop goes to the first bound of the impl that asks for the provider trait or its consumer
/// trait and is another than the current one. So the search passes the context's impl of the
/// consumer trait by delegation, that delegation, a redirect, and the table of an aggregate
/// provider, none of which has an impl of its own.
///
/// Postcondition: the owner is a type of the program with an impl of the returned trait of its own.
/// It is another type than the context for the provider trait, and the context for the consumer
/// trait.
///
/// Precondition: that of [`CanReadProviderBound`].
#[cgp_fn(CanFindWiredOwner)]
#[uses(
    CanReadProviderBound,
    CanReadBoundParts,
    CanReadTraitRef,
    CanReadImplObligations,
    CanFindConsumerTrait,
    CanRecognizeLocalType,
    CanFindOwnerImpl
)]
#[use_type(
    HasDefIdType.DefId,
    HasObligationType.Obligation,
    HasTraitRefType.TraitRef,
    HasBoundPartsType.{open BoundParts},
    HasDispatchedOwnerType.{open DispatchedOwner},
)]
pub fn wired_owner(&self, bound: TraitRef) -> Option<DispatchedOwner> {
    let (mut current, context) = self.provider_bound(bound)?;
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
        let BoundParts { trait_did, owner } = parts(current);
        let kind = match (trait_did == provider_trait, owner == context) {
            (true, false) => DispatchMismatchOwner::Provider,
            (false, true) => DispatchMismatchOwner::PayloadImpl,
            // The context's own delegation, or a consumer trait of another type.
            _ => continue,
        };
        if self.is_local_type(owner) && self.owner_has_impl_of(trait_did, owner) {
            return Some(DispatchedOwner {
                owner,
                kind,
                trait_did,
            });
        }
    }
    None
}
