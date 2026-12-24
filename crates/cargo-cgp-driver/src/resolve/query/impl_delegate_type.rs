//! Reading what a wiring entry maps its key to.

use cargo_cgp_facts::{DelegateReader, DelegateReaderComponent, HasDefIdType, HasTyType};
use cargo_cgp_item_names::DELEGATE_ASSOC;
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

use crate::resolve::query::HasTcx;

/// The value of an impl's `Delegate` associated type, or `None` when the impl declares no
/// `Delegate`. A wiring entry maps its key to that value, the entry being a `DelegateComponent`
/// impl or a `cgp_namespace!` entry's namespace-trait impl.
pub fn impl_delegate_type<'tcx>(tcx: TyCtxt<'tcx>, impl_did: DefId) -> Option<Ty<'tcx>> {
    tcx.associated_items(impl_did)
        .in_definition_order()
        .find(|item| item.name().as_str() == DELEGATE_ASSOC)
        .map(|item| {
            tcx.type_of(item.def_id)
                .instantiate_identity()
                .skip_norm_wip()
        })
}

/// Reads the type off the impl's associated item, as [`impl_delegate_type`] does.
#[cgp_impl(new ReadDelegateItem)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> DelegateReader {
    fn delegate_of(&self, impl_did: DefId) -> Option<Ty> {
        impl_delegate_type(self.tcx(), impl_did)
    }
}
