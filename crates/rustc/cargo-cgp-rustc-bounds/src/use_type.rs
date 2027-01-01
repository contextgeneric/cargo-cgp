//! What the decision on the type that a context binds an abstract type to asks of the compiler.

use cargo_cgp_bounds::{
    HasUseTypeProviderType, UseTypeProvider, UseTypeReader, UseTypeReaderComponent,
};
use cargo_cgp_facts::{HasTraitRefType, HasTyType};
use cargo_cgp_item_names::{CGP_TYPE_CRATE, USE_TYPE_TYPE};
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty};

/// Recognizes `UseType` by its definition, and reads the obligation's arguments.
#[cgp_impl(new ReadUseTypeObligation)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasUseTypeProviderType.{open UseTypeProvider},
)]
impl<'tcx> UseTypeReader {
    fn use_type_provider(&self, obligation: TraitRef) -> Option<UseTypeProvider> {
        let tcx = self.tcx();
        let ty::Adt(provider, args) = obligation.self_ty().kind() else {
            return None;
        };
        if !is_cgp_item(tcx, provider.did(), USE_TYPE_TYPE, CGP_TYPE_CRATE) {
            return None;
        }
        let erase = |ty: Ty| tcx.erase_and_anonymize_regions(ty);
        // The context is the first type argument after `Self`: a component's lifetime parameters
        // sort ahead of it.
        let mut types = obligation.args.types().skip(1).map(erase);
        Some(UseTypeProvider {
            ty: erase(args.type_at(0)),
            context: types.next()?,
            params: types.collect(),
        })
    }
}
