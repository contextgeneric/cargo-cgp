//! What the decision on a provider for other arguments asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cargo_cgp_providers::{HasProviderSlotType, ImplMatcher, ImplMatcherComponent, ProviderSlot};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_render::render_ty;
use cargo_cgp_rustc_solver::fresh_impl_ref;
use cgp::prelude::*;
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::{self, Ty, TyCtxt, TypingMode, Unnormalized};
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

/// Matches one argument at a time, with fresh variables for the impl's parameters.
#[cgp_impl(new MatchOneArgument)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasProviderSlotType.{open ProviderSlot},
)]
impl<'tcx> ImplMatcher {
    fn own_impls(&self, slot: &ProviderSlot) -> Vec<DefId> {
        let tcx = self.tcx();
        let Some(provider_def) = slot.provider.ty_adt_def() else {
            return Vec::new();
        };
        tcx.all_impls(slot.provider_trait)
            .filter(|&impl_did| {
                tcx.impl_trait_ref(impl_did)
                    .skip_binder()
                    .self_ty()
                    .ty_adt_def()
                    .is_some_and(|def| def.did() == provider_def.did())
            })
            .collect()
    }

    fn slot_arguments(&self, slot: &ProviderSlot) -> Vec<(usize, Ty)> {
        slot.obligation
            .args
            .iter()
            .enumerate()
            .skip(1)
            .filter_map(|(position, arg)| Some((position, arg.as_type()?)))
            .collect()
    }

    fn accepts(&self, impl_did: DefId, position: usize, ty: Ty) -> bool {
        accepts(self.tcx(), impl_did, position, ty)
    }

    fn written_argument(&self, impl_did: DefId, position: usize) -> String {
        let tcx = self.tcx();
        render_ty(tcx, taken_argument(tcx, impl_did, position))
    }

    fn parameter_name(&self, trait_did: DefId, position: usize) -> String {
        let tcx = self.tcx();
        let param = tcx.generics_of(trait_did).param_at(position, tcx);
        param.name.to_string()
    }
}

/// Whether the impl `impl_did` takes `required` as the type argument at `index` of its trait
/// reference, its own generic parameters standing for any type. The other arguments are not
/// considered, so each position is judged on its own. An associated type counts as the type that it
/// stands for, and as any type where a parameter decides it that `required` does not settle.
fn accepts<'tcx>(tcx: TyCtxt<'tcx>, impl_did: DefId, index: usize, required: Ty<'tcx>) -> bool {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let (_, impl_ref) = fresh_impl_ref(&infcx, impl_did);
    let (cause, env) = (ObligationCause::dummy(), ty::ParamEnv::empty());
    let written = Unnormalized::new_wip(impl_ref.args.type_at(index));
    let written = ocx.normalize(&cause, env, written);
    ocx.eq(&cause, env, written, required).is_ok() && ocx.try_evaluate_obligations().no_errors()
}

/// The type argument at `index` of the trait reference of the impl `impl_did`. Its own parameters
/// stay open, so they print as `_` (`Result<_, _>`) rather than as the names that a library's impl
/// gives them.
///
/// An associated type gives the type that it stands for. When one of the impl's parameters decides
/// an associated type in it, the whole argument stays as the impl writes it.
fn taken_argument<'tcx>(tcx: TyCtxt<'tcx>, impl_did: DefId, index: usize) -> Ty<'tcx> {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let written = fresh_impl_ref(&infcx, impl_did).1.args.type_at(index);
    let settled = ocx.normalize(
        &ObligationCause::dummy(),
        ty::ParamEnv::empty(),
        Unnormalized::new_wip(written),
    );
    let is_settled = ocx.evaluate_obligations_error_on_ambiguity().no_errors();
    let taken = if is_settled { settled } else { written };
    tcx.erase_and_anonymize_regions(infcx.deeply_resolve_ignoring_regions(taken))
}
