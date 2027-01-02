//! The question of whether a type implements a trait by an impl of its own.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTyType};

/// Finding whether a type has an impl of a trait of its own.
#[cgp_component(OwnerImplFinder)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanFindOwnerImpl {
    /// Whether an impl of the trait `trait_did`, in this crate or another, is written for the
    /// struct, enum, or union of `owner`, whatever arguments the impl gives it. So an impl for
    /// `Store<u16>` counts for `Store<u8>` too.
    ///
    /// An impl for a type parameter is written for no type, so it does not count, although it can
    /// make `owner` implement the trait. A type of another kind has no impl of its own here.
    fn owner_has_impl_of(&self, trait_did: DefId, owner: Ty) -> bool;
}
