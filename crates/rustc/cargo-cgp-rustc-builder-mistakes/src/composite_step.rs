//! Reading from the compiler what the decision on a composite's steps asks.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/builder-mistakes.md`.

use cargo_cgp_builder_mistakes::{
    CompositeImplRecognizer, CompositeImplRecognizerComponent, OutputBoundLister,
    OutputBoundListerComponent,
};
use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_macro_impls::is_cgp_builder_impl;
use cgp::prelude::*;
use rustc_middle::ty::Ty;
use rustc_span::def_id::DefId;

/// Recognizes the impl by the macro that its tokens come from, as [`is_cgp_builder_impl`] does.
#[cgp_impl(new RecognizeBuilderExpansion)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> CompositeImplRecognizer {
    fn is_composite_impl(&self, impl_did: DefId) -> bool {
        is_cgp_builder_impl(self.tcx(), impl_did)
    }
}

/// Reads the projection clauses of the impl.
#[cgp_impl(new ReadProjectionClauses)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> OutputBoundLister {
    fn output_bounds(&self, impl_did: DefId) -> Vec<(DefId, Ty, Ty)> {
        let tcx = self.tcx();
        tcx.clauses_of(impl_did)
            .clauses
            .iter()
            .filter_map(|(clause, _)| clause.as_projection_clause())
            .map(|projection| projection.skip_binder())
            .filter_map(|projection| {
                let bound = projection.projection_term.trait_ref(tcx);
                Some((bound.def_id, bound.self_ty(), projection.term.as_type()?))
            })
            .collect()
    }
}
