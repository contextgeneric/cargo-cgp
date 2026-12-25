//! What the search for the owner of a dispatched variant's associated type asks of the compiler.

use cargo_cgp_dispatch::{UseContextRecognizer, UseContextRecognizerComponent};
use cargo_cgp_facts::HasTyType;
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, USE_CONTEXT_TYPE};
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty};

/// Recognizes the provider by its definition.
#[cgp_impl(new RecognizeUseContextByDefId)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> UseContextRecognizer {
    fn is_use_context(&self, ty: Ty) -> bool {
        matches!(
            ty.kind(),
            ty::Adt(def, _)
                if is_cgp_item(self.tcx(), def.did(), USE_CONTEXT_TYPE, CGP_COMPONENT_CRATE)
        )
    }
}
