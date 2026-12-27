//! The questions of what a variant's payload is, and of what the program can implement for it.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cgp::prelude::*;

/// Finding an impl that is written for the kind of a payload.
#[cgp_component(PayloadImplFinder)]
#[prefix(@cargo_cgp.dispatch in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanFindPayloadImpl {
    /// Whether an impl of the trait `trait_did`, in this crate or another, is written for the kind
    /// of type that `payload` is, whatever arguments the impl gives it. The kind is the struct, the
    /// enum, or the union, or for a built-in type its form, such as a shared reference or a tuple
    /// of two. So an impl for `Tagged<u8>` counts for `Tagged<u16>` too, and one for `&Circle` for
    /// `&Square`.
    ///
    /// An impl for a type parameter is written for no kind, so the one of `#[cgp_auto_dispatch]`
    /// does not count. A `payload` that is a type parameter or an unresolved associated type has
    /// none.
    fn payload_has_impl_of(&self, trait_did: DefId, payload: Ty) -> bool;
}

/// Checking the variants of an enum.
#[cgp_component(VariantChecker)]
#[prefix(@cargo_cgp.dispatch in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanCheckVariant {
    /// Whether `ty` is an enum that declares a variant of the name `variant`, whichever crate
    /// defines it.
    fn declares_variant(&self, ty: Ty, variant: &str) -> bool;
}

/// Reading what the first variant of an enum holds.
#[cgp_component(FirstPayloadReader)]
#[prefix(@cargo_cgp.dispatch in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanReadFirstPayload {
    /// The type that the first variant of the enum `ty` holds, as the enum declares it, with the
    /// arguments of `ty` in place of its parameters and its lifetimes erased. An associated type
    /// in it is not resolved.
    ///
    /// `None` where `ty` is no enum or has no variant, and where its first variant has no field or
    /// several.
    fn first_payload(&self, ty: Ty) -> Option<Ty>;
}

/// Telling a payload that the program can implement a trait for from any other.
#[cgp_component(LocalPayloadRecognizer)]
#[prefix(@cargo_cgp.dispatch in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeLocalPayload {
    /// Whether `payload` is a struct, an enum, or a union that the crate being compiled defines,
    /// or a trait object of one of its traits, also behind a reference and inside `Box` or `Pin`,
    /// at any depth. The compiler accepts an impl for such a type beside the one that
    /// `#[cgp_auto_dispatch]` writes for a type parameter, as long as the type does not meet the
    /// bounds of that one.
    ///
    /// The answer is `false` for an associated type, also where it stands for such a type.
    fn is_local_payload(&self, payload: Ty) -> bool;
}
