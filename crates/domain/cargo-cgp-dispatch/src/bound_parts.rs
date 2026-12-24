//! The question of which trait a bound asks for, and of which type.

use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cgp::prelude::*;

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
        /// The type, with its lifetimes erased.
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
