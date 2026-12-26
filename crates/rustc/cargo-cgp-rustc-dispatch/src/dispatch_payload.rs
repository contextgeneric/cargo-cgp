//! What the decisions on a dispatched payload ask of the compiler.

use cargo_cgp_dispatch::{
    AutoDispatchRecognizer, AutoDispatchRecognizerComponent, FirstPayloadReader,
    FirstPayloadReaderComponent, LocalPayloadRecognizer, LocalPayloadRecognizerComponent,
    PayloadImplFinder, PayloadImplFinderComponent, VariantChecker, VariantCheckerComponent,
};
use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cargo_cgp_rustc_dispatch_walks::is_auto_dispatch_trait;
use cargo_cgp_rustc_handle::{HasTcx, is_local_to_orphan_rule};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty};
use rustc_span::def_id::DefId;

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

/// Reads the first variant off the enum's declaration.
#[cgp_impl(new ReadFirstPayload)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> FirstPayloadReader {
    fn first_payload(&self, ty: Ty) -> Option<Ty> {
        let ty::Adt(def, args) = ty.kind() else {
            return None;
        };
        if !def.is_enum() {
            return None;
        }
        let first = def.variants().iter().next()?;
        let [field] = first.fields.raw.as_slice() else {
            return None;
        };
        let payload = field.ty(self.tcx(), args).skip_norm_wip();
        Some(self.tcx().erase_and_anonymize_regions(payload))
    }
}

/// Recognizes the payload by the orphan rule, as [`is_local_to_orphan_rule`] reads it.
#[cgp_impl(new RecognizeByOrphanRule)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> LocalPayloadRecognizer {
    fn is_local_payload(&self, payload: Ty) -> bool {
        is_local_to_orphan_rule(payload)
    }
}
