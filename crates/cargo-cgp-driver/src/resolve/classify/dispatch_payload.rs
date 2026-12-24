//! Reading an ordinary bound that a `#[cgp_auto_dispatch]` walk's step puts on a variant's payload.

use cargo_cgp_dispatch::{
    AutoDispatchRecognizer, AutoDispatchRecognizerComponent, BoundParts, BoundPartsReader,
    BoundPartsReaderComponent, DispatchPayload, DispatchStep, FieldlessVariant, HasBoundPartsType,
    PayloadFix, PayloadWithoutTrait,
};
use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cargo_cgp_leaf::Leaf;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::def_id::DefId;

use crate::resolve::query::{
    HasTcx, dispatch_step_payload, dispatch_walk_method, is_auto_dispatch_trait, is_nil,
};

/// Reads the trait and the type off the bound.
#[cgp_impl(new ReadBoundParts)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasBoundPartsType.{open BoundParts},
)]
impl<'tcx> BoundPartsReader {
    fn bound_parts(&self, bound: TraitRef) -> BoundParts {
        BoundParts {
            trait_did: bound.def_id,
            owner: self.tcx().erase_and_anonymize_regions(bound.self_ty()),
        }
    }
}

/// Recognizes the trait by its impls, as [`is_auto_dispatch_trait`] does.
#[cgp_impl(new RecognizeByWalkImpl)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> AutoDispatchRecognizer {
    fn is_auto_dispatch_trait(&self, trait_did: DefId) -> bool {
        is_auto_dispatch_trait(self.tcx(), trait_did)
    }
}

/// The dispatch step whose own bound the ordinary bound `leaf_ref` is, the fact
/// [`bound_leaf_shape`](cargo_cgp_leaf::bound_leaf_shape) reads first, or `None` for
/// any other bound.
///
/// The fact holds when `parent` is a step of a dispatch walk, `leaf_ref`'s trait is a
/// `#[cgp_auto_dispatch]` trait, and `leaf_ref`'s `Self` is the step's payload. The payload must
/// also have no impl of the trait beside the macro's blanket impl. A payload with an impl of its
/// own that fails deeper keeps the ordinary bound, since implementing the trait is then not the
/// fix.
pub fn dispatch_step_fact<'tcx>(
    tcx: TyCtxt<'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
) -> Option<DispatchStep> {
    let parent = parent?;
    let payload = tcx.erase_and_anonymize_regions(leaf_ref.self_ty());
    dispatch_step_payload(tcx, parent.self_ty())
        .filter(|&(_, step_payload)| step_payload == payload)
        .filter(|_| {
            dispatch_walk_method(tcx, parent.def_id).is_some()
                && is_auto_dispatch_trait(tcx, leaf_ref.def_id)
                && tcx
                    .non_blanket_impls_for_ty(leaf_ref.def_id, payload)
                    .next()
                    .is_none()
        })
        .map(|(variant, _)| DispatchStep {
            variant,
            payload: if is_nil(tcx, payload) {
                DispatchPayload::Nil
            } else {
                DispatchPayload::Type
            },
        })
}

/// The [`Leaf::PayloadWithoutTrait`] for the ordinary bound `leaf_ref` on the payload of the
/// variant `variant`, which the walk's `context` dispatches.
pub fn payload_leaf<'tcx>(
    tcx: TyCtxt<'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    context: Ty<'tcx>,
    variant: String,
) -> Leaf {
    let payload = tcx.erase_and_anonymize_regions(leaf_ref.self_ty());
    Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
        payload: payload.to_string(),
        owner: enum_with_variant(tcx, context, &variant),
        variant,
        trait_name: tcx.item_name(leaf_ref.def_id).to_string(),
        fix: PayloadFix {
            local: is_local_payload(payload),
        },
    })
}

/// The [`Leaf::FieldlessVariant`] for the ordinary bound `leaf_ref` on the `Nil` payload of the
/// fieldless variant `variant`, which the walk's `context` dispatches.
pub fn fieldless_leaf<'tcx>(
    tcx: TyCtxt<'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    context: Ty<'tcx>,
    variant: String,
) -> Leaf {
    Leaf::FieldlessVariant(FieldlessVariant {
        owner: enum_with_variant(tcx, context, &variant),
        variant,
        trait_name: tcx.item_name(leaf_ref.def_id).to_string(),
    })
}

/// The walk's context, printed, when it is an enum that declares `variant`: the enum whose
/// variants the walk dispatches to. A context reached otherwise, such as a provider's, is not
/// named.
fn enum_with_variant<'tcx>(tcx: TyCtxt<'tcx>, context: Ty<'tcx>, variant: &str) -> Option<String> {
    let ty::Adt(def, _) = context.kind() else {
        return None;
    };
    (def.is_enum() && def.variants().iter().any(|v| v.name.as_str() == variant))
        .then(|| tcx.erase_and_anonymize_regions(context).to_string())
}

/// Whether the checked crate may implement a trait for `payload` beside a blanket impl over types
/// an upstream crate could extend: a type of the checked crate, behind any `#[fundamental]`
/// wrappers such as `Box`, which count as local for coherence.
fn is_local_payload(payload: Ty<'_>) -> bool {
    match payload.kind() {
        ty::Adt(def, args) if def.is_fundamental() => {
            args.types().next().is_some_and(is_local_payload)
        }
        ty::Adt(def, _) => def.did().is_local(),
        _ => false,
    }
}
