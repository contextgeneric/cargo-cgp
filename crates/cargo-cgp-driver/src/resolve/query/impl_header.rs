//! What an impl implements, as a fact.

use cargo_cgp_facts::{
    HasDefIdType, HasImplHeaderType, HasTyType, ImplHeader, ImplHeaderReader,
    ImplHeaderReaderComponent,
};
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_middle::ty::Ty;
use rustc_span::def_id::DefId;

/// Reads the impl's trait reference.
#[cgp_impl(new ReadImplTraitRef)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasImplHeaderType.{open ImplHeader},
)]
impl<'tcx> ImplHeaderReader {
    fn impl_header(&self, impl_did: DefId) -> ImplHeader {
        let trait_ref = self.tcx().impl_trait_ref(impl_did).skip_binder();
        ImplHeader {
            trait_did: trait_ref.def_id,
            self_type: trait_ref.self_ty(),
            // The arguments begin with `Self`.
            first_argument: trait_ref.args.types().nth(1),
        }
    }
}
