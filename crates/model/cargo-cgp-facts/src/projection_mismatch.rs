//! A requirement on an associated type that does not hold.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTraitRefType, HasTyType};

/// An associated type of another type than the required one, over the context's types.
#[cgp_module(HasProjectionMismatchType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasTraitRefType.TraitRef)]
pub mod projection_mismatch_types {
    use super::{HasDefIdType, HasTraitRefType, HasTyType};

    /// A requirement such as `<App as HasErrorType>::Error == AppError` that does not hold. Its
    /// lifetimes are erased, one that the requirement is generic over by a `for<'a>` included.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ProjectionMismatch {
        /// The trait with its arguments, `App: HasErrorType`.
        pub trait_ref: TraitRef,
        /// The trait alone, `HasErrorType`.
        pub trait_did: DefId,
        /// The type whose associated type is required, `App`.
        pub owner: Ty,
        /// The declaration of the associated type, `Error`.
        pub assoc_did: DefId,
        /// The associated type itself, `<App as HasErrorType>::Error`. It stands for the type that
        /// the owner gives, where the program settles one.
        pub alias: Ty,
        /// The type that is required, `AppError`. It can hold an associated type in its turn.
        pub expected: Ty,
    }
}
