//! Choosing the impl that a requirement is read through.

use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::{self, TyCtxt, TypingMode};
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::ObligationCtxt;

use crate::match_impl;

/// The impl whose header unifies with `obligation` ([`match_impl`]), or `None` when none does. The
/// readers of an impl's clauses ask this function, so that the cause, its mismatch, and the type in
/// its help come from one impl.
///
/// An impl with a **concrete `Self`**, a struct or an enum, comes before a **blanket** one, whose
/// `Self` is a parameter. A provider has both: its own impl, and CGP's delegation blanket
/// `impl<P: DelegateComponent> Shower<…> for P`. Only the own impl leads to the cause, since a
/// provider that wires nothing does not delegate. A blanket is not left out, because it is the only
/// impl for many contexts, as that of a getter trait is. Among several of one kind, the first in
/// the order of definition is taken.
pub fn matched_impl<'tcx>(tcx: TyCtxt<'tcx>, obligation: ty::PolyTraitRef<'tcx>) -> Option<DefId> {
    let (blanket, concrete): (Vec<DefId>, Vec<DefId>) =
        tcx.all_impls(obligation.def_id()).partition(|&did| {
            matches!(
                tcx.impl_trait_ref(did).skip_binder().self_ty().kind(),
                ty::Param(_)
            )
        });
    let mut impls = concrete.into_iter().chain(blanket);
    impls.find(|&impl_did| {
        let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
        match_impl(&ObligationCtxt::new(&infcx), obligation, impl_did).is_some()
    })
}
