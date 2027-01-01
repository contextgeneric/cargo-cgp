//! The questions of which abstract type a key binds, and by which short names a program can write
//! such a key.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTyType};

/// An abstract type with the names that lead to it, over the context's types.
#[cgp_module(HasBoundTypeType)]
#[use_type(HasDefIdType.DefId)]
pub mod bound_type_types {
    use super::HasDefIdType;

    /// The abstract type that a key binds.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct BoundType {
        /// The consumer trait, such as `HasScalarType`.
        pub consumer: DefId,
        /// The associated type of that trait, such as `Scalar`.
        pub assoc: DefId,
        /// The alias of the key that a `type` statement names, such as
        /// `scalar_type_provider::Scalar`. A key of `cgp` 0.8.0 has none, and neither has that of
        /// `HasType`.
        pub short_name: Option<DefId>,
    }
}

/// Finding the abstract type that a key binds.
#[cgp_component(BoundTypeFinder)]
#[use_type(HasTyType.Ty, HasBoundTypeType.BoundType)]
pub trait CanFindBoundType {
    /// The abstract type whose key is `key`, whatever arguments the key has, or `None` when `key`
    /// is not the key of an abstract type, as [`CanReadAbstractType`](crate::CanReadAbstractType)
    /// tells one.
    fn bound_type(&self, key: Ty) -> Option<BoundType>;
}

/// Finding abstract types by the short name of their key.
#[cgp_component(ShortNameFinder)]
#[use_type(HasBoundTypeType.BoundType)]
pub trait CanFindShortNames {
    /// The abstract types whose key has the short name `name`: first those of this crate, and then
    /// those whose short name is public and can be reached through a direct dependency, as far as
    /// [`CanFindImportPath`](crate::CanFindImportPath) searches.
    ///
    /// Postcondition: each of them has a short name.
    ///
    /// Only a short name in a module that `#[cgp_type]` names by default is found, as
    /// `is_short_name_path` of the crate `cargo-cgp-item-names` tells it. Those of a provider trait
    /// with a name of its own, such as `provide_scalar::Scalar`, are left out.
    fn short_names_called(&self, name: &str) -> Vec<BoundType>;
}
