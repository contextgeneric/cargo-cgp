//! The questions of which trait a bound asks for, of which type, and for which context.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTraitRefType, HasTyType};

/// The parts of a bound, over the context's types.
#[cgp_module(HasBoundPartsType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod bound_parts_types {
    use super::{HasDefIdType, HasTyType};

    /// A trait and the type that it is asked of, such as `HasArea` of `Square`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct BoundParts {
        /// The trait.
        pub trait_did: DefId,
        /// The type, with its lifetimes erased, except one that a `for<'a>` around the bound
        /// introduces, as `for<'a> View<'a>: CanGreet` does. So the type can differ from the same
        /// one below that bound, where the lifetime is erased.
        pub owner: Ty,
    }
}

/// Reading the parts of a bound.
#[cgp_component(BoundPartsReader)]
#[use_type(HasTraitRefType.TraitRef, HasBoundPartsType.BoundParts)]
pub trait CanReadBoundParts {
    /// The trait that `bound` asks for, and the type that it is on.
    fn bound_parts(&self, bound: TraitRef) -> BoundParts;
}

/// Reading the context that a provider has to serve.
#[cgp_component(ProviderContextReader)]
#[use_type(HasTraitRefType.TraitRef, HasTyType.Ty)]
pub trait CanReadProviderContext {
    /// The context that `bound`, a bound of a provider trait, asks the provider to serve: the first
    /// type argument of the trait after the provider. `None` when the trait takes no type. Its
    /// lifetimes are erased, except one that a `for<'a>` around the bound introduces.
    ///
    /// Any other trait with a type argument has an answer too, that argument. So a decision has to
    /// know that the trait is a component's.
    fn provider_context(&self, bound: TraitRef) -> Option<Ty>;
}
