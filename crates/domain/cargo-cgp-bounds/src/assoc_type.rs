//! Naming the cause that an associated type is another type than the required one.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{
    CanNameItem, CanNameType, CanPrintTy, CanReadAbstractType, CanRecognizeDeadEndLookup,
    CanResolveProjection, HasDefIdType, HasProjectionMismatchType, HasTraitRefType, HasTyType,
    ProjectionMismatch,
};
use cgp::prelude::*;

use crate::{AssocTypeMismatch, DispatchMismatchOwner};

/// What gives the associated type of a dispatched variant, over the context's types.
#[cgp_module(HasDispatchedOwnerType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod dispatched_owner_types {
    use super::{DispatchMismatchOwner, HasDefIdType, HasTyType};

    /// The provider or the payload whose impl gives the type.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct DispatchedOwner {
        /// The provider or the payload, such as `SummarizePen` or `Pen`, with its lifetimes erased.
        pub owner: Ty,
        /// Which of the two `owner` is.
        pub kind: DispatchMismatchOwner,
        /// The trait that `owner` implements: the provider trait, the consumer trait, or the trait
        /// that `#[cgp_auto_dispatch]` dispatches.
        pub trait_did: DefId,
    }
}

/// Finding what gives the associated type of a dispatched variant.
#[cgp_component(DispatchedOwnerFinder)]
#[use_type(HasTraitRefType.TraitRef, HasDispatchedOwnerType.DispatchedOwner)]
pub trait CanFindDispatchedOwner {
    /// What gives an associated type of `bound`, when the obligation `parent` above it is a step of
    /// the walk that dispatches an enum to its variants. Where `bound` asks `UseContext` for a
    /// provider trait, it is what the context's wiring reaches for the payload.
    ///
    /// `None` when `parent` is no such step, when the trait of `bound` is neither a provider trait
    /// nor one that `#[cgp_auto_dispatch]` dispatches, and when the wiring reaches no type of the
    /// program's own that gives the associated type. The search in the wiring follows a fixed
    /// number of impls, so it also ends where the wiring leads back to itself.
    ///
    /// Precondition: `bound` holds no lifetime that a `for<'a>` around it introduces.
    fn dispatched_owner(&self, bound: TraitRef, parent: TraitRef) -> Option<DispatchedOwner>;
}

/// The cause that the associated type of `mismatch` is another type than the required one, for a
/// failure that is about `context` and under the obligation `parent`. It is dropped when the type
/// is the `Delegate` of a lookup that is a dead-end, which is no cause.
///
/// Postcondition:
///
/// - the owner and the trait are those of the mismatch, or below a step of a dispatch those of what
///   gives the variant's type;
/// - the type that the owner gives reads as `_` where the program does not settle it;
/// - the required type has the type that it resolves to beside it exactly where the program settles
///   one, and that one prints otherwise;
/// - the component is the key by which a context chooses the type, where the trait of the mismatch
///   declares an abstract type.
///
/// Precondition: the trait of the mismatch is not `HasField`, whose `Value` is the type of a field.
/// Beside it, that of [`CanPrintTy`], and the lifetimes of `context` are erased.
#[cgp_fn(CanNameAssocTypeMismatch)]
#[uses(
    CanRecognizeDeadEndLookup,
    CanFindDispatchedOwner,
    CanResolveProjection,
    CanReadAbstractType,
    CanNameItem,
    CanNameType,
    CanPrintTy
)]
#[use_type(
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProjectionMismatchType.{open ProjectionMismatch},
    HasDispatchedOwnerType.{open DispatchedOwner},
)]
pub fn assoc_type_mismatch(
    &self,
    mismatch: &ProjectionMismatch,
    context: Ty,
    parent: Option<TraitRef>,
) -> Claim<AssocTypeMismatch> {
    let ProjectionMismatch {
        trait_ref,
        trait_did,
        owner,
        assoc_did,
        alias,
        expected,
    } = *mismatch;
    if self.is_dead_end_lookup(trait_ref, context, parent) {
        return Claim::Drop;
    }
    let dispatched: Option<DispatchedOwner> =
        parent.and_then(|parent| self.dispatched_owner(trait_ref, parent));
    let (owner, named_trait) = match dispatched {
        Some(dispatched) => (dispatched.owner, dispatched.trait_did),
        None => (owner, trait_did),
    };
    let resolved = |ty| self.resolve_projection(ty).map(|ty| self.print_ty(ty));
    let required = self.print_ty(expected);
    let component = self.abstract_type_key(trait_did);
    Claim::Take(AssocTypeMismatch {
        assoc: self.item_name(assoc_did),
        trait_name: self.item_name(named_trait),
        owner: self.print_ty(owner),
        // A required type can name another associated type, so what it resolves to goes beside the
        // form that the provider wrote.
        expected_normalized: resolved(expected).filter(|resolved| *resolved != required),
        expected: required,
        actual: resolved(alias).unwrap_or_else(|| "_".to_owned()),
        component: component.map(|key| self.type_name(key).unwrap_or_else(|| self.print_ty(key))),
        dispatch: dispatched.map(|dispatched| dispatched.kind),
    })
}
