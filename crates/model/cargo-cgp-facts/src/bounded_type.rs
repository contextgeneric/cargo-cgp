//! The question of which types an impl bounds by a trait.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTyType};

/// Listing what an impl bounds by a trait.
#[cgp_component(BoundedTypeLister)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanListBoundedTypes {
    /// The types that the bounds of the impl `impl_did` are on, of those by the trait `trait_did`,
    /// whatever arguments the trait has there. An impl that declares no such bound gives none.
    ///
    /// The types stand in the compiler's order of the bounds, which is not always the written one,
    /// and a type that has two such bounds stands there twice.
    fn types_bounded_by(&self, impl_did: DefId, trait_did: DefId) -> Vec<Ty>;
}
