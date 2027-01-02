//! What the decision on conflicting impls asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cgp::prelude::*;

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

/// Recognizing the trait whose impls stand beside those of every entry and provider.
#[cgp_component(ProviderMarkerRecognizer)]
#[prefix(@cargo_cgp.wiring_conflicts in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeProviderMarker {
    /// Whether `trait_did` is CGP's `IsProviderFor`, and not a trait of the program with that name.
    fn is_provider_marker(&self, trait_did: DefId) -> bool;
}

/// Recognizing two impls that the compiler can reject as conflicting.
#[cgp_component(ImplOverlapRecognizer)]
#[prefix(@cargo_cgp.wiring_conflicts in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeImplOverlap {
    /// Whether the impls `one` and `other` are of one trait and cover a common case, with some
    /// choice of the parameters of each.
    ///
    /// The headers of the impls alone decide. A bound of an impl is not asked, so two impls that a
    /// bound keeps apart overlap here. An associated type in a header is not replaced by the type
    /// that it stands for, and nothing is promised of an impl with one.
    fn do_impls_overlap(&self, one: DefId, other: DefId) -> bool;
}

/// Describing the namespace that an entry is in.
#[cgp_component(NamespaceDescriber)]
#[prefix(@cargo_cgp.wiring_conflicts in DefaultNamespace)]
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

/// Comparing the keys of two entries, each of which may hold parameters of its impl.
#[cgp_component(KeyComparer)]
#[prefix(@cargo_cgp.wiring_conflicts in DefaultNamespace)]
#[use_type(HasTyType.Ty, HasConflictSideType.ConflictSide)]
pub trait CanCompareKeys {
    /// Whether the key of `general` matches every key that the key of `specific` does, with some
    /// choice of the parameters of `general`. The key of a path covers the longer paths beneath it,
    /// since a macro leaves its end open.
    fn covers_key(&self, general: &ConflictSide, specific: &ConflictSide) -> bool;

    /// The most general key that both entries map, or `None` when they share none.
    ///
    /// The key is written with the type parameters of `second`, where it leaves them open. A part
    /// that only the key of `first` leaves open prints as `_`, and so does a const parameter that
    /// both do. When `first` is the longer path, its open end is such a part, and the key has no
    /// wording. Lifetimes are erased from the key.
    fn shared_key(&self, first: &ConflictSide, second: &ConflictSide) -> Option<Ty>;
}
