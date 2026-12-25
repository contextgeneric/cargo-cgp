//! The question of which impls stand at a place.

use cargo_cgp_byte_range::ByteRange;
use cgp::prelude::*;

use crate::{HasDefIdType, HasTyType};

/// An impl that a decision finds by its place, over the context's types.
#[cgp_module(HasLocalImplType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod local_impl_types {
    use super::{HasDefIdType, HasTyType};

    /// One trait impl that this crate holds.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct LocalImpl {
        /// The impl.
        pub impl_did: DefId,
        /// The trait that it implements.
        pub trait_did: DefId,
        /// The type that it implements the trait for. One that the impl names through an associated
        /// type stays that associated type, whatever it stands for.
        pub self_ty: Ty,
    }
}

/// Listing the impls at a place in the source.
#[cgp_component(LocalImplLister)]
#[use_type(HasLocalImplType.LocalImpl)]
pub trait CanListLocalImpls {
    /// Every trait impl of this crate that is spanned on exactly the bytes `range`, whether a macro
    /// or the program wrote it, in the order in which the items of the expanded program stand. The
    /// items of a module stand where the module does. So of the impls that one attribute site
    /// gives, an earlier attribute's comes first, and of those that one macro of the program gives,
    /// the one that it writes first.
    ///
    /// The carets of an error on two conflicting impls are the spans of the two. A wiring macro
    /// spans each impl of an entry on the entry's key, and a check macro on its table up to that
    /// key. So one place can hold several impls, and their expansions differ, which the bytes leave
    /// out.
    fn local_impls_at(&self, range: ByteRange) -> Vec<LocalImpl>;
}
