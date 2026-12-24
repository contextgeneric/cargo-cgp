//! What the decision on conflicting impls asks of the compiler.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cgp::prelude::*;

/// An impl that a conflict may be about, over the context's types.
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
        /// The type that it implements the trait for.
        pub self_ty: Ty,
    }
}

/// One of two entries that conflict, over the context's types.
#[cgp_module(HasConflictSideType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod conflict_side_types {
    use super::{HasDefIdType, HasTyType};

    /// An entry of a wiring table or of a namespace.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ConflictSide {
        /// The impl that the entry stands for.
        pub impl_did: DefId,
        /// The key that the entry maps, a type parameter of the impl where it covers every key.
        pub key: Ty,
    }
}

/// Listing the impls at a place in the source.
#[cgp_component(LocalImplLister)]
#[use_type(HasLocalImplType.LocalImpl)]
pub trait CanListLocalImpls {
    /// Every trait impl of this crate that is spanned on exactly the bytes `range`, whether a macro
    /// or the program wrote it. Of the impls that one attribute site gives, an earlier attribute's
    /// comes first.
    ///
    /// A conflict's carets are the spans of the two impls. A macro spans each impl of an entry on
    /// the entry's key, so one place can hold several, and their expansions differ, which the bytes
    /// leave out.
    fn local_impls_at(&self, range: ByteRange) -> Vec<LocalImpl>;
}

/// Recognizing the trait whose impls stand beside those of every entry and provider.
#[cgp_component(ProviderMarkerRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeProviderMarker {
    /// Whether `trait_did` is CGP's `IsProviderFor`, and not a trait of the program with that name.
    fn is_provider_marker(&self, trait_did: DefId) -> bool;
}

/// Describing the namespace that an entry is in.
#[cgp_component(NamespaceDescriber)]
#[use_type(HasDefIdType.DefId)]
pub trait CanDescribeNamespace {
    /// The namespace that the impl `impl_did` has an entry in, as a program names it: by its trait
    /// alone, such as `AppNamespace`, or with the arguments that come before the table, such as
    /// `DefaultImpls1<ShowImplComponent>`.
    ///
    /// A type among the arguments prints as in the compiler's own messages, by its shortest path
    /// and with its lifetimes erased.
    ///
    /// Precondition: the error that the decision is on names a type, so the compiler has worked out
    /// its shortest paths.
    fn describe_namespace(&self, impl_did: DefId) -> String;
}

/// Telling whether a type is, or holds, a parameter of its impl.
#[cgp_component(ParamRecognizer)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeParam {
    /// Whether `ty` is a type parameter itself, as the key of an entry for every key is.
    fn is_type_param(&self, ty: Ty) -> bool;

    /// Whether `ty` is or holds a parameter of the impl that names it: a type, a lifetime, or a
    /// constant.
    fn holds_param(&self, ty: Ty) -> bool;
}

/// Comparing the keys of two entries, each of which may hold parameters of its impl.
#[cgp_component(KeyComparer)]
#[use_type(HasTyType.Ty, HasConflictSideType.ConflictSide)]
pub trait CanCompareKeys {
    /// Whether the key of `general` matches every key that the key of `specific` does, with some
    /// choice of the parameters of `general`. The key of a path covers the longer paths beneath it,
    /// since a macro leaves its end open.
    fn covers_key(&self, general: &ConflictSide, specific: &ConflictSide) -> bool;

    /// The most general key that both entries map, or `None` when they share none.
    ///
    /// The key is written with the parameters of `second`, where it leaves them open. A part that
    /// only the key of `first` leaves open prints as `_`. When `first` is the longer path, its open
    /// end is such a part, and the key has no wording. Lifetimes are erased from the key.
    fn shared_key(&self, first: &ConflictSide, second: &ConflictSide) -> Option<Ty>;
}
