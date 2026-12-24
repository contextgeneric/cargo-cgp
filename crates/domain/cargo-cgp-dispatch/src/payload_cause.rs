//! Naming the cause that a payload without a dispatched trait is.

use cargo_cgp_facts::{
    CanNameItem, CanPrintTy, CanReadDispatchStep, CanReadDispatchWalk, CanRecognizeNil,
    HasTraitRefType, HasTyType,
};
use cgp::prelude::*;

use crate::{
    BoundParts, CanCheckVariant, CanFindPayloadImpl, CanReadBoundParts, CanRecognizeAutoDispatch,
    CanRecognizeLocalPayload, DispatchLeaf, FieldlessVariant, HasBoundPartsType, PayloadFix,
    PayloadWithoutTrait,
};

/// The cause that `bound` is, where the obligation `parent` above it is the step of a walk that
/// `#[cgp_auto_dispatch]` generates, and `bound` asks the payload of the step's variant for the
/// dispatched trait. `context` is the type that the failure is about.
///
/// Postcondition:
///
/// - The cause names the variant. It is a fieldless one where the payload is `Nil`, and otherwise
///   one whose payload lacks the trait.
/// - The enum is named where `context` is an enum that declares the variant. A context that the
///   walk is reached from in another way, such as a provider's, is not.
/// - `None` where `parent` is no step, where `bound` is on another type than the payload or on a
///   trait that is not dispatched, and where an impl of the trait is written for the kind of the
///   payload. Such an impl fails further down, so implementing the trait is not the fix.
///
/// The step of any walk counts. One that `#[derive_dispatch]` generates asks for a provider, and
/// not for a trait of the payload, so no bound below it is taken.
///
/// Precondition: `bound` does not hold, and that of [`CanPrintTy`].
#[cgp_fn(CanNamePayloadCause)]
#[uses(
    CanReadBoundParts,
    CanReadDispatchStep,
    CanReadDispatchWalk,
    CanRecognizeAutoDispatch,
    CanFindPayloadImpl,
    CanRecognizeNil,
    CanCheckVariant,
    CanRecognizeLocalPayload,
    CanNameItem,
    CanPrintTy
)]
#[use_type(HasTyType.Ty, HasTraitRefType.TraitRef, HasBoundPartsType.{open BoundParts})]
pub fn payload_cause(
    &self,
    bound: TraitRef,
    context: Ty,
    parent: Option<TraitRef>,
) -> Option<DispatchLeaf> {
    let step: BoundParts = self.bound_parts(parent?);
    let BoundParts { trait_did, owner } = self.bound_parts(bound);
    let (variant, payload) = self.dispatch_step_payload(step.owner)?;
    if payload != owner {
        return None;
    }
    self.dispatch_walk_method(step.trait_did)?;
    if !self.is_auto_dispatch_trait(trait_did) || self.payload_has_impl_of(trait_did, payload) {
        return None;
    }
    let trait_name = self.item_name(trait_did);
    let owner = self
        .declares_variant(context, &variant)
        .then(|| self.print_ty(context));
    if self.is_nil(payload) {
        return Some(DispatchLeaf::FieldlessVariant(FieldlessVariant {
            variant,
            trait_name,
            owner,
        }));
    }
    Some(DispatchLeaf::PayloadWithoutTrait(PayloadWithoutTrait {
        payload: self.print_ty(payload),
        variant,
        trait_name,
        owner,
        fix: PayloadFix {
            local: self.is_local_payload(payload),
        },
    }))
}
