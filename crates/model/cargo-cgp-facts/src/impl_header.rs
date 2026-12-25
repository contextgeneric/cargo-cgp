//! The question of what an impl implements, and for which types.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTyType};

/// What an impl implements, over the context's types.
#[cgp_module(HasImplHeaderType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod impl_header_types {
    use super::{HasDefIdType, HasTyType};

    /// What an impl implements, and for which types.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ImplHeader {
        /// The trait.
        pub trait_did: DefId,
        /// The type that the impl is for.
        pub self_type: Ty,
        /// The first type among the trait's arguments, as the context is in the impl of a provider,
        /// or `None` when the trait takes no type.
        pub first_argument: Option<Ty>,
    }
}

/// Reading what an impl implements.
#[cgp_component(ImplHeaderReader)]
#[use_type(HasDefIdType.DefId, HasImplHeaderType.ImplHeader)]
pub trait CanReadImplHeader {
    /// The trait of the impl `impl_did`, with the types that the impl is over.
    ///
    /// Precondition: `impl_did` is the impl of a trait.
    fn impl_header(&self, impl_did: DefId) -> ImplHeader;
}
