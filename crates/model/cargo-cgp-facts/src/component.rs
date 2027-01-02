//! The questions of which traits and which key make up a component.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTyType};

/// Finding the provider trait that a consumer trait routes to.
#[cgp_component(ProviderTraitFinder)]
#[use_type(HasDefIdType.DefId)]
pub trait CanFindProviderTrait {
    /// The provider trait of the component whose consumer trait is `trait_did`, or `None` when
    /// `trait_did` is no consumer trait, as a provider trait and the trait of a `#[cgp_fn]` are
    /// not.
    fn provider_trait_of(&self, trait_did: DefId) -> Option<DefId>;
}

/// Finding the consumer trait that routes to a provider trait.
#[cgp_component(ConsumerTraitFinder)]
#[use_type(HasDefIdType.DefId)]
pub trait CanFindConsumerTrait {
    /// The consumer trait of the component whose provider trait is `provider_did`, or `None` when
    /// `provider_did` is no provider trait, or when the consumer trait is `skip`.
    ///
    /// The search reads the impls of every trait but `skip`. A decision on an error that the
    /// compiler reports while it reads the impl of a trait has to skip that trait, since the
    /// compiler cannot read the impl again within that reading.
    fn consumer_trait_of(&self, provider_did: DefId, skip: Option<DefId>) -> Option<DefId>;
}

/// Reading the key that a provider trait is wired by.
#[cgp_component(ComponentKeyReader)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadComponentKey {
    /// The key of the component whose provider trait is `trait_did`, such as `GreeterComponent`, or
    /// `None` when `trait_did` is no provider trait. A key that takes parameters holds those of the
    /// component's declaration.
    ///
    /// CGP's own `CanUseComponent` has an answer too, its parameter, since its impl has the form of
    /// a provider trait's. A decision that can meet it has to tell it apart first.
    fn component_key_of(&self, trait_did: DefId) -> Option<Ty>;
}

/// Finding the provider trait that a key wires.
#[cgp_component(KeyedTraitFinder)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanFindKeyedTrait {
    /// The provider trait of the component whose key is `key`, whatever arguments the key has, or
    /// `None` when `key` is no component's key, as a path or a type of a dispatch table is not.
    fn provider_trait_keyed_by(&self, key: Ty) -> Option<DefId>;
}

/// Listing the type parameters of a component.
#[cgp_component(ComponentParamsReader)]
#[use_type(HasTyType.Ty)]
pub trait CanReadComponentParams {
    /// The names of the type parameters of the component whose key is `key`, in the order that the
    /// component declares them. A lookup that is redirected to a path appends one segment for each.
    ///
    /// A component without a type parameter has none, and neither has a type that is no component's
    /// key.
    fn component_params(&self, key: Ty) -> Vec<String>;
}

/// Reading the key by which a context chooses an abstract type.
#[cgp_component(AbstractTypeReader)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadAbstractType {
    /// The key of the abstract type that the consumer trait `trait_did` declares, or `None` when it
    /// declares none. A context chooses the type by an entry of that key with `UseType`.
    ///
    /// A component that declares anything beside one associated type is no abstract type, and
    /// neither is one whose provider trait `UseType` does not implement.
    fn abstract_type_key(&self, trait_did: DefId) -> Option<Ty>;
}
