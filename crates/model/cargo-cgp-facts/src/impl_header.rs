//! The question of what an impl implements, and for which types, and what follows from it for the
//! context.

use cgp::prelude::*;

use crate::{CanRecognizeParam, HasDefIdType, HasTyType};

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

/// The type parameter that stands for the context in the impl `impl_did` of a definition, and
/// whether it is the type that the impl is for, as in the impl of a `#[cgp_fn]`. In that of a
/// `#[cgp_impl]`, it is the first argument of the provider trait. `None` for an impl over a type of
/// the program.
#[cgp_fn]
#[uses(CanReadImplHeader, CanRecognizeParam)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasImplHeaderType.{open ImplHeader})]
pub fn generated_context(&self, impl_did: DefId) -> Option<(Ty, bool)> {
    let header: ImplHeader = self.impl_header(impl_did);
    if self.is_type_param(header.self_type) {
        return Some((header.self_type, true));
    }
    let first = header.first_argument?;
    self.is_type_param(first).then_some((first, false))
}
