//! Choosing the impl that a requirement is read through.

use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_infer::traits::ObligationCause;
use rustc_middle::ty::{self, TyCtxt, TypingMode, Unnormalized};
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::ObligationCtxt;

use crate::{fresh_impl_ref, match_impl};

/// The impl that the program means for `obligation`, among those whose header unifies with it
/// ([`match_impl`]), or `None` when none does. The readers of an impl's clauses ask this function,
/// so that the cause, its mismatch, and the type in its help come from one impl.
///
/// The impl with the **most special header** is meant, one that is an instance of the others.
/// Rust accepts two impls that match one type only when a bound of one of them fails for every
/// type that both cover. Beside `impl Shower<Local> for ShowIt`, that is the bound of
/// `impl<T: Copy> Shower<T> for ShowIt`. So the bound is no cause, and meeting it would make the
/// two impls overlap.
///
/// CGP's delegation blanket, `impl<P: DelegateComponent> Shower<…> for P`, is the least special
/// impl of its trait. A provider's own impl therefore comes before it, and it is still chosen for a
/// type that has no impl of its own.
///
/// Postcondition: the result is the [`most_special_impl`] of the impls that unify.
pub fn matched_impl<'tcx>(tcx: TyCtxt<'tcx>, obligation: ty::PolyTraitRef<'tcx>) -> Option<DefId> {
    let impls = tcx.all_impls(obligation.def_id());
    let matching = impls.filter(|&impl_did| header_unifies(tcx, obligation, impl_did));
    most_special_impl(tcx, matching)
}

/// Whether the header of `impl_did` unifies with `obligation` ([`match_impl`]), its bounds aside.
pub fn header_unifies<'tcx>(
    tcx: TyCtxt<'tcx>,
    obligation: ty::PolyTraitRef<'tcx>,
    impl_did: DefId,
) -> bool {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    match_impl(&ObligationCtxt::new(&infcx), obligation, impl_did).is_some()
}

/// The impl with the most special header among `impls`, or `None` when there is none.
///
/// Precondition: the impls are of one trait, in the order of their definition.
/// Postcondition: the header of no other one of `impls` is more special than that of the result.
/// Where several such impls are left, one with a concrete `Self` comes before a blanket one, and
/// otherwise the order of definition decides.
pub fn most_special_impl(tcx: TyCtxt<'_>, impls: impl IntoIterator<Item = DefId>) -> Option<DefId> {
    let (blanket, concrete): (Vec<DefId>, Vec<DefId>) = impls
        .into_iter()
        .partition(|&impl_did| is_blanket_impl(tcx, impl_did));
    // One pass is enough. An impl that lost to an earlier choice loses to a later one too, since
    // each choice is an instance of the one that it replaces.
    concrete.into_iter().chain(blanket).reduce(|chosen, other| {
        let replaces = is_instance(tcx, other, chosen) && !is_instance(tcx, chosen, other);
        if replaces { other } else { chosen }
    })
}

/// Whether the header of `impl_did` has a bare parameter as its `Self`, so that it takes any type.
pub fn is_blanket_impl(tcx: TyCtxt<'_>, impl_did: DefId) -> bool {
    let header = tcx.impl_trait_ref(impl_did).skip_binder();
    matches!(header.self_ty().kind(), ty::Param(_))
}

/// Whether some choice of the parameters of the impl `general` makes its header that of the impl
/// `special`, whose own parameters are not chosen. Lifetimes and bounds are not considered. An
/// associated type is the type that it stands for, and any type where a parameter decides it.
fn is_instance(tcx: TyCtxt<'_>, special: DefId, general: DefId) -> bool {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let (cause, env) = (ObligationCause::dummy(), ty::ParamEnv::empty());
    let special = tcx.impl_trait_ref(special).instantiate_identity();
    let special = ocx.normalize(&cause, env, special);
    let (_, general) = fresh_impl_ref(&infcx, general);
    let general = ocx.normalize(&cause, env, Unnormalized::new_wip(general));
    ocx.eq(&cause, env, special, general).is_ok()
}
