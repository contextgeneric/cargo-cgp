//! Deciding what gives the associated type of a dispatched variant.

use cargo_cgp_bounds::{
    DispatchMismatchOwner, DispatchedOwner, DispatchedOwnerFinder, DispatchedOwnerFinderComponent,
    HasDispatchedOwnerType,
};
use cargo_cgp_facts::{
    BoundParts, CanReadBoundParts, CanReadComponentKey, CanReadDispatchWalk, HasBoundPartsType,
    HasTraitRefType, HasTyType,
};
use cgp::prelude::*;

use crate::CanRecognizeAutoDispatch;
use crate::type_giver::CanFindTypeGiver;
use crate::wired_owner::CanFindWiredOwner;

/// Telling the provider that stands for the context from any other type.
#[cgp_component(UseContextRecognizer)]
#[prefix(@cargo_cgp.dispatch in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeUseContext {
    /// Whether `ty` is CGP's `UseContext`, the provider that calls the context itself. It is the
    /// inner provider of `UseDispatch` where the program names none.
    fn is_use_context(&self, ty: Ty) -> bool;
}

/// Finds the owner by the kind of the dispatch:
///
/// - **A trait of `#[cgp_auto_dispatch]`:** the payload's own impl gives the type. Where the
///   payload is an enum that the macro implements the trait for, it is the payload that the first
///   variants lead to, since the program does not write the enum's impl.
/// - **A provider trait, under `#[derive_dispatch]`:** the provider that the bound is on gives it.
///   `UseContext` names no implementation, so there the owner is what the context's wiring reaches:
///   a provider that the program defines, or the context by its own impl of the consumer trait.
///
/// Any other trait has its type from the enum, as a payload has the `Error` that it imports when it
/// is its own context. So its bound has no owner.
#[cgp_impl(new SearchDispatchedOwner)]
#[uses(
    CanReadBoundParts,
    CanReadDispatchWalk,
    CanReadComponentKey,
    CanRecognizeAutoDispatch,
    CanRecognizeUseContext,
    CanFindWiredOwner,
    CanFindTypeGiver
)]
#[use_type(
    HasTraitRefType.TraitRef,
    HasBoundPartsType.{open BoundParts},
    HasDispatchedOwnerType.{open DispatchedOwner},
)]
impl DispatchedOwnerFinder {
    fn dispatched_owner(&self, bound: TraitRef, parent: TraitRef) -> Option<DispatchedOwner> {
        self.dispatch_walk_method(self.bound_parts(parent).trait_did)?;
        let BoundParts { trait_did, owner } = self.bound_parts(bound);
        let (owner, kind) = if self.component_key_of(trait_did).is_some() {
            if self.is_use_context(owner) {
                return self.wired_owner(bound);
            }
            (owner, DispatchMismatchOwner::Provider)
        } else if self.is_auto_dispatch_trait(trait_did) {
            let giver = self.type_giver(trait_did, owner);
            (giver, DispatchMismatchOwner::PayloadImpl)
        } else {
            return None;
        };
        Some(DispatchedOwner {
            owner,
            kind,
            trait_did,
        })
    }
}
