//! Reading from the compiler what the decision on conflicting impls asks.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-conflicts.md`.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, IS_PROVIDER_FOR_TRAIT};
use cargo_cgp_wiring_conflicts::{
    ConflictSide, HasConflictSideType, HasLocalImplType, KeyComparer, KeyComparerComponent,
    LocalImpl, LocalImplLister, LocalImplListerComponent, NamespaceDescriber,
    NamespaceDescriberComponent, ParamRecognizer, ParamRecognizerComponent,
    ProviderMarkerRecognizer, ProviderMarkerRecognizerComponent,
};
use cgp::prelude::*;
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _, TypingMode};
use rustc_span::DUMMY_SP;
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

use crate::resolve::query::{
    HasTcx, RustcFactTypes, byte_range, is_cgp_item, local_trait_impls, render_lookup_trait,
};

/// Lists the impls by a scan of the crate's, comparing each one's span.
#[cgp_impl(new ListImplsBySpan)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasLocalImplType.{open LocalImpl},
)]
impl<'tcx> LocalImplLister {
    fn local_impls_at(&self, range: ByteRange) -> Vec<LocalImpl> {
        let tcx = self.tcx();
        local_trait_impls(tcx)
            .map(|local| local.to_def_id())
            .filter(|&impl_did| byte_range(tcx.def_span(impl_did)) == range)
            .map(|impl_did| {
                let trait_ref = tcx
                    .impl_trait_ref(impl_did)
                    .instantiate_identity()
                    .skip_norm_wip();
                LocalImpl {
                    impl_did,
                    trait_did: trait_ref.def_id,
                    self_ty: trait_ref.self_ty(),
                }
            })
            .collect()
    }
}

/// Compares the trait's name and the crate that defines it.
#[cgp_impl(new RecognizeIsProviderFor)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ProviderMarkerRecognizer {
    fn is_provider_marker(&self, trait_did: DefId) -> bool {
        is_cgp_item(
            self.tcx(),
            trait_did,
            IS_PROVIDER_FOR_TRAIT,
            CGP_COMPONENT_CRATE,
        )
    }
}

/// Describes the trait of the impl, as [`render_lookup_trait`] does.
#[cgp_impl(new DescribeLookupTrait)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> NamespaceDescriber {
    fn describe_namespace(&self, impl_did: DefId) -> String {
        render_lookup_trait(self.tcx(), impl_did)
    }
}

/// Reads the kind and the flags of the compiler's type.
#[cgp_impl(new RecognizeParamByKind)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> ParamRecognizer {
    fn is_type_param(&self, ty: Ty) -> bool {
        matches!(ty.kind(), ty::Param(_))
    }

    fn holds_param(&self, ty: Ty) -> bool {
        ty.has_param()
    }
}

/// Unifies the keys in an inference context of their own.
#[cgp_impl(new CompareKeysByUnifying)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasConflictSideType.{open ConflictSide},
)]
impl<'tcx> KeyComparer {
    fn covers_key(&self, general: &ConflictSide, specific: &ConflictSide) -> bool {
        covers(self.tcx(), general, specific)
    }

    fn shared_key(&self, first: &ConflictSide, second: &ConflictSide) -> Option<Ty> {
        shared_key(self.tcx(), first, second)
    }
}

/// Whether `general`'s key matches every key `specific`'s does: the general entry's impl
/// parameters, made fresh inference variables, unify with the specific key, whose own parameters
/// stay rigid. A path entry covers the longer paths beneath it, since its key leaves the tail open.
fn covers<'tcx>(
    tcx: TyCtxt<'tcx>,
    general: &ConflictSide<RustcFactTypes<'tcx>>,
    specific: &ConflictSide<RustcFactTypes<'tcx>>,
) -> bool {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let args = infcx.fresh_args_for_item(DUMMY_SP, general.impl_did);
    let pattern = ty::EarlyBinder::bind(tcx, general.key)
        .instantiate(tcx, args)
        .skip_norm_wip();
    ocx.eq(
        &ObligationCause::dummy(),
        ty::ParamEnv::empty(),
        pattern,
        specific.key,
    )
    .is_ok()
}

/// The most general key both entries map: their keys, each with its impl's parameters made fresh
/// inference variables, unified, then the second entry's key with each parameter set to the value
/// the unification gives it. A parameter that unified only with another open parameter stays a
/// parameter, as a path's open tail does, so it renders as the entry wrote it, and a part of a
/// value the first key leaves open renders as `_`. `None` when the keys do not unify.
fn shared_key<'tcx>(
    tcx: TyCtxt<'tcx>,
    first: &ConflictSide<RustcFactTypes<'tcx>>,
    second: &ConflictSide<RustcFactTypes<'tcx>>,
) -> Option<Ty<'tcx>> {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let first_args = infcx.fresh_args_for_item(DUMMY_SP, first.impl_did);
    let second_args = infcx.fresh_args_for_item(DUMMY_SP, second.impl_did);
    let key_at = |side: &ConflictSide<RustcFactTypes<'tcx>>, args| {
        ty::EarlyBinder::bind(tcx, side.key)
            .instantiate(tcx, args)
            .skip_norm_wip()
    };
    ocx.eq(
        &ObligationCause::dummy(),
        ty::ParamEnv::empty(),
        key_at(first, first_args),
        key_at(second, second_args),
    )
    .ok()?;
    let args = ty::GenericArgs::for_item(tcx, second.impl_did, |param, _| {
        let value = infcx.deeply_resolve_ignoring_regions(second_args[param.index as usize]);
        match value.as_type() {
            Some(ty) if ty.is_ty_var() => tcx.mk_param_from_def(param),
            _ => value,
        }
    });
    let shared = key_at(second, args);
    Some(tcx.erase_and_anonymize_regions(shared))
}
