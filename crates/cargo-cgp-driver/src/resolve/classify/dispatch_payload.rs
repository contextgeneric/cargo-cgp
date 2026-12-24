//! What the decisions on a dispatched payload ask of the compiler.

use cargo_cgp_dispatch::{
    AutoDispatchRecognizer, AutoDispatchRecognizerComponent, BoundParts, BoundPartsReader,
    BoundPartsReaderComponent, HasBoundPartsType, LocalPayloadRecognizer,
    LocalPayloadRecognizerComponent, PayloadImplFinder, PayloadImplFinderComponent, VariantChecker,
    VariantCheckerComponent,
};
use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty};
use rustc_span::def_id::DefId;

use crate::resolve::query::{HasTcx, is_auto_dispatch_trait};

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

/// Looks the impls up by the compiler's index of them, which files each under the kind of its type.
#[cgp_impl(new LookUpImplsOfKind)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> PayloadImplFinder {
    fn payload_has_impl_of(&self, trait_did: DefId, payload: Ty) -> bool {
        self.tcx()
            .non_blanket_impls_for_ty(trait_did, payload)
            .next()
            .is_some()
    }
}

/// Reads the variants off the enum's declaration.
#[cgp_impl(new ReadVariantNames)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> VariantChecker {
    fn declares_variant(&self, ty: Ty, variant: &str) -> bool {
        matches!(
            ty.kind(),
            ty::Adt(def, _)
                if def.is_enum() && def.variants().iter().any(|v| v.name.as_str() == variant)
        )
    }
}

/// Recognizes the payload by the crate of its definition, as [`is_local_payload`] does.
#[cgp_impl(new RecognizeFundamental)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> LocalPayloadRecognizer {
    fn is_local_payload(&self, payload: Ty) -> bool {
        is_local_payload(payload)
    }
}

/// Whether the checked crate may implement a trait for `payload` beside a blanket impl over types
/// an upstream crate could extend: a type of the checked crate, behind any `#[fundamental]`
/// wrappers such as `Box`, which count as local for coherence. A reference is fundamental too, and
/// is not looked into.
pub fn is_local_payload(payload: Ty<'_>) -> bool {
    match payload.kind() {
        ty::Adt(def, args) if def.is_fundamental() => {
            args.types().next().is_some_and(is_local_payload)
        }
        ty::Adt(def, _) => def.did().is_local(),
        _ => false,
    }
}
