//! The trait that a method call means, of several with the method.

use cargo_cgp_facts::{CallTrait, narrow_candidates};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DELEGATE_COMPONENT_TRAIT};
use cargo_cgp_rustc_components::{consumer_provider_trait, provider_blanket_marker};
use cargo_cgp_rustc_handle::find_cgp_trait;
use cargo_cgp_rustc_method_calls::MethodCall;
use cargo_cgp_rustc_solver::holds;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _, Upcast as _};
use rustc_span::def_id::DefId;

use crate::{is_trait_in_scope, traits_with_method};

/// The traits that `call` on `context` can mean, as [`traits_with_method()`] gives them: those in
/// scope at the call, as far as [`narrow_candidates`] leaves them.
///
/// A blanket trait has no component, and counts as wired.
pub fn traits_meant<'tcx>(
    tcx: TyCtxt<'tcx>,
    call: &MethodCall<'tcx>,
    context: Ty<'tcx>,
) -> Vec<(DefId, DefId, CallTrait)> {
    traits_meant_among(tcx, call, context, |trait_did| {
        is_trait_in_scope(tcx, call.hir_id, trait_did)
    })
}

/// What [`traits_meant`] gives, for the traits that `admits` accepts in place of those in scope.
pub fn traits_meant_among<'tcx>(
    tcx: TyCtxt<'tcx>,
    call: &MethodCall<'tcx>,
    context: Ty<'tcx>,
    admits: impl Fn(DefId) -> bool,
) -> Vec<(DefId, DefId, CallTrait)> {
    let mut candidates = traits_with_method(tcx, call.method);
    candidates.retain(|&(trait_did, _, _)| admits(trait_did));
    // The receiver is an input beside the arguments.
    let inputs = call.args.len() + 1;
    narrow_candidates(
        candidates,
        |&(_, method_did, _)| {
            tcx.fn_sig(method_did)
                .skip_binder()
                .inputs()
                .skip_binder()
                .len()
                == inputs
        },
        |&(trait_did, _, kind)| kind == CallTrait::Blanket || is_wired(tcx, context, trait_did),
    )
}

/// Whether the wiring of `context` has an entry for the component of `consumer_did`, its own or
/// one of a namespace that it joins. The entry can lead to nothing, as a redirect does whose path
/// is not registered.
fn is_wired<'tcx>(tcx: TyCtxt<'tcx>, context: Ty<'tcx>, consumer_did: DefId) -> bool {
    let marker = consumer_provider_trait(tcx, consumer_did)
        .and_then(|provider_did| provider_blanket_marker(tcx, provider_did));
    let table = find_cgp_trait(tcx, DELEGATE_COMPONENT_TRAIT, CGP_COMPONENT_CRATE);
    let (Some(marker), Some(table)) = (marker, table) else {
        return false;
    };
    // The key of a component with parameters of its own is not known here.
    if marker.has_param() {
        return false;
    }
    let entry = ty::TraitRef::new(tcx, table, [context, marker]);
    holds(tcx, ty::Binder::dummy(entry).upcast(tcx))
}
