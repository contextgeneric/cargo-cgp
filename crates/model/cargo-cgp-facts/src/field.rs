//! The questions of which field a requirement is about, and of which field a program meant.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTraitRefType, HasTyType};

/// A requirement on a field, over the context's types.
#[cgp_module(HasFieldBoundType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod field_bound_types {
    use super::{HasDefIdType, HasTyType};

    /// The parts of a requirement such as `App: HasField<Symbol!("name")>`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct FieldBound {
        /// The trait `HasField` itself.
        pub trait_did: DefId,
        /// The type that has to have the field, `App`, with its lifetimes erased.
        pub owner: Ty,
        /// The tag of the field, `Symbol!("name")`. The field of a tuple struct has an `Index` for
        /// its tag, and a program can write any other type there.
        pub tag: Ty,
    }
}

/// Reading a requirement on a field.
#[cgp_component(FieldBoundReader)]
#[use_type(HasTraitRefType.TraitRef, HasFieldBoundType.FieldBound)]
pub trait CanReadFieldBound {
    /// The parts of `bound` when its trait is CGP's `HasField`, or `None` for any other trait, a
    /// program's own of that name included.
    fn field_bound(&self, bound: TraitRef) -> Option<FieldBound>;
}

/// Finding the field that a program meant by a name.
#[cgp_component(SimilarFieldFinder)]
#[use_type(HasTyType.Ty)]
pub trait CanFindSimilarField {
    /// The field of the struct `owner` whose name is a likely slip of `name`, such as `first_name`
    /// for `frist_name`: the closest one, and the first declared among several that are as close.
    ///
    /// `None` when no name is close, and when `owner` has no fields with names, as a tuple struct
    /// and an enum have none. A field of exactly the name `name` is no slip of it.
    fn similar_field(&self, owner: Ty, name: &str) -> Option<String>;
}
