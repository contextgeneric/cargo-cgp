//! Reading an ordinary bound that a `#[cgp_auto_dispatch]` walk's step puts on a variant's payload.

use cargo_cgp_error_processing::{
    BoundLeafFacts, BoundLeafShape, DispatchPayload, DispatchStep, Leaf, PayloadFix,
    bound_leaf_shape,
};
use rustc_middle::ty::{self, Ty, TyCtxt};

use crate::config::{CGP_FIELD_CRATE, EITHER_TYPE, FIELD_TYPE};
use crate::resolve::query::{
    decode_symbol, dispatch_walk_method, is_auto_dispatch_trait, is_cgp_item, is_nil,
};

/// The [`Leaf::PayloadWithoutTrait`] or [`Leaf::FieldlessVariant`] that the ordinary bound
/// `leaf_ref` is, when [`bound_leaf_shape`] reads it so, and `None` for any other bound.
///
/// The dispatch fact holds when `parent` is a step of a dispatch walk, `leaf_ref`'s trait is a
/// `#[cgp_auto_dispatch]` trait, and `leaf_ref`'s `Self` is the step's payload. The payload must
/// also have no impl of the trait beside the macro's blanket impl. A payload with an impl of its
/// own that fails deeper keeps the ordinary bound, since implementing the trait is then not the
/// fix.
pub fn dispatch_payload_leaf<'tcx>(
    tcx: TyCtxt<'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    context: Ty<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
) -> Option<Leaf> {
    let parent = parent?;
    let payload = tcx.erase_and_anonymize_regions(leaf_ref.self_ty());
    let dispatch_step = step_payload(tcx, parent)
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
        });
    let trait_name = || tcx.item_name(leaf_ref.def_id).to_string();
    match bound_leaf_shape(BoundLeafFacts { dispatch_step }) {
        BoundLeafShape::PayloadWithoutTrait { variant } => Some(Leaf::PayloadWithoutTrait {
            payload: payload.to_string(),
            owner: enum_with_variant(tcx, context, &variant),
            variant,
            trait_name: trait_name(),
            fix: PayloadFix {
                local: is_local_payload(payload),
            },
        }),
        BoundLeafShape::FieldlessVariant { variant } => Some(Leaf::FieldlessVariant {
            owner: enum_with_variant(tcx, context, &variant),
            variant,
            trait_name: trait_name(),
        }),
        BoundLeafShape::Ordinary => None,
    }
}

/// The variant and the payload of a dispatch walk's step, when `step`'s `Self` is
/// `Either<Field<Tag, Value>, Rest>` with a `Symbol!` tag: the tag's name and `Value`.
fn step_payload<'tcx>(tcx: TyCtxt<'tcx>, step: ty::TraitRef<'tcx>) -> Option<(String, Ty<'tcx>)> {
    let ty::Adt(either, args) = step.self_ty().kind() else {
        return None;
    };
    if !is_cgp_item(tcx, either.did(), EITHER_TYPE, CGP_FIELD_CRATE) {
        return None;
    }
    let ty::Adt(field, field_args) = args.type_at(0).kind() else {
        return None;
    };
    if !is_cgp_item(tcx, field.did(), FIELD_TYPE, CGP_FIELD_CRATE) {
        return None;
    }
    let variant = decode_symbol(tcx, field_args.type_at(0))?;
    Some((
        variant,
        tcx.erase_and_anonymize_regions(field_args.type_at(1)),
    ))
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
