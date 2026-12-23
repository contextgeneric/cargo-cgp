//! Causes in the payload of a dispatched variant.

use cgp::prelude::*;

use crate::diagnosis::leaf::PayloadFix;

/// A cause in the payload of a dispatched variant. Each variant has the name it has in
/// [`Leaf`](crate::diagnosis::Leaf), so the enum widens into that one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, CgpData)]
pub enum DispatchLeaf {
    /// A variant's payload without the dispatched trait.
    PayloadWithoutTrait(PayloadWithoutTrait),
    /// A fieldless variant under a dispatch walk.
    FieldlessVariant(FieldlessVariant),
}

/// A payload of an enum's variant that lacks the trait a `#[cgp_auto_dispatch]` trait's walk
/// dispatches to it. The macro implements the trait for the enum by calling each variant's
/// payload, so its blanket impl requires every payload to implement the trait.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PayloadWithoutTrait {
    /// The payload's type, e.g. `Square`.
    pub payload: String,
    /// The variant that holds it, e.g. `Square`.
    pub variant: String,
    /// The dispatched trait, e.g. `HasArea`.
    pub trait_name: String,
    /// The enum, when the walk's context is the enum that declares the variant, e.g. `Shape`.
    pub owner: Option<String>,
    /// Whether the crate may implement the trait for the payload. Like
    /// [`NearMiss`](super::NearMiss), it is not part of the leaf's identity.
    pub fix: PayloadFix,
}

/// A fieldless variant of an enum under a `#[cgp_auto_dispatch]` trait's walk. The walk reads
/// its payload as `Nil`, which lacks the trait. An impl for `Nil` would conflict with the
/// macro's blanket impl.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldlessVariant {
    /// The variant, e.g. `Empty`.
    pub variant: String,
    /// The dispatched trait, e.g. `HasArea`.
    pub trait_name: String,
    /// The enum, when the walk's context is the enum that declares the variant, e.g. `Shape`.
    pub owner: Option<String>,
}
