//! What an impl bounds by a trait, as a fact.

use cargo_cgp_facts::{BoundedTypeLister, BoundedTypeListerComponent, HasDefIdType, HasTyType};
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_middle::ty::Ty;
use rustc_span::def_id::DefId;

/// Reads the trait clauses of the impl.
#[cgp_impl(new ReadImplClauses)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> BoundedTypeLister {
    fn types_bounded_by(&self, impl_did: DefId, trait_did: DefId) -> Vec<Ty> {
        self.tcx()
            .clauses_of(impl_did)
            .clauses
            .iter()
            .filter_map(|(clause, _)| clause.as_trait_clause())
            .map(|bound| bound.skip_binder().trait_ref)
            .filter(|trait_ref| trait_ref.def_id == trait_did)
            .map(|trait_ref| trait_ref.self_ty())
            .collect()
    }
}
