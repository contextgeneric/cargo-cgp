//! What a type that the program writes through another one stands on.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cgp::prelude::*;

/// A type that another definition gives, over the context's types.
#[cgp_module(HasWrittenAliasType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod written_alias_types {
    use super::{HasDefIdType, HasTyType};

    /// How the program writes a type that it does not name directly.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum WrittenAlias {
        /// The associated type `item` of `trait_did` for `self_ty`, as in `<Self as Trait>::Item`.
        Associated {
            /// The associated type.
            item: DefId,
            /// The trait that declares it.
            trait_did: DefId,
            /// The type whose associated type it is.
            self_ty: Ty,
        },
        /// Another one, such as the hidden type of a returned `impl Trait`.
        Other,
    }
}

/// Reading how a type is written.
#[cgp_component(WrittenAliasReader)]
#[prefix(@cargo_cgp.body_mistakes in DefaultNamespace)]
#[use_type(HasTyType.Ty, HasWrittenAliasType.WrittenAlias)]
pub trait CanReadWrittenAlias {
    /// What `ty` is written over when it is an associated type or a hidden one, or `None` for a
    /// type that names itself, such as a struct, a reference, or a type parameter. A type alias of
    /// the program, `type Port = u16`, reads as its type.
    ///
    /// An associated type inside another type, as in `Vec<Self::Item>`, does not count.
    fn written_alias(&self, ty: Ty) -> Option<WrittenAlias>;
}
