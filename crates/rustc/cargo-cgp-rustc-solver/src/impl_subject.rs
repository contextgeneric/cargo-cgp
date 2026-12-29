//! Which types the matched impl is written for.

use cargo_cgp_facts::HasObligationType;
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_walk::{ImplSubjectRecognizer, ImplSubjectRecognizerComponent};
use cgp::prelude::*;
use rustc_middle::ty::{self, TyCtxt};

use crate::matched_impl;

/// Reads the `Self` type in the header of the impl that [`matched_impl`] chooses.
#[cgp_impl(new ReadImplSubject)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>})]
impl<'tcx> ImplSubjectRecognizer {
    fn is_met_by_impl_for_type(&self, obligation: Obligation) -> bool {
        let tcx: TyCtxt<'tcx> = self.tcx();
        let trait_ref = obligation.map_bound(|clause| clause.trait_ref);
        matched_impl(tcx, trait_ref).is_some_and(|impl_did| {
            let subject = tcx.impl_trait_ref(impl_did).skip_binder().self_ty();
            !matches!(subject.kind(), ty::Param(_))
        })
    }
}
