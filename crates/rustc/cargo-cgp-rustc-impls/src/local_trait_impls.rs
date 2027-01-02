//! The trait impls the crate being compiled writes.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{
    HasDefIdType, HasLocalImplType, HasTyType, LocalImpl, LocalImplLister, LocalImplListerComponent,
};
use cargo_cgp_rustc_handle::{HasTcx, byte_range};
use cgp::prelude::*;
use rustc_hir::def::DefKind;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::{DefId, LocalDefId};

/// Every trait impl (`impl Trait for Ty`, not an inherent impl) the local crate defines, in the
/// order the crate's items are listed. The caller keeps the impls it wants, such as those at a
/// diagnostic's span.
pub fn local_trait_impls(tcx: TyCtxt<'_>) -> impl Iterator<Item = LocalDefId> {
    tcx.hir_crate_items(())
        .definitions()
        .filter(move |&local| matches!(tcx.def_kind(local), DefKind::Impl { of_trait: true }))
}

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
