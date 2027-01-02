//! Reading from the compiler what the decision on an overlap with a dispatched trait asks.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/dispatch-overlaps.md`.

use cargo_cgp_dispatch_overlaps::{
    AutoDispatchImplRecognizer, AutoDispatchImplRecognizerComponent, BuiltInTypeRecognizer,
    BuiltInTypeRecognizerComponent,
};
use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_macro_impls::is_cgp_auto_dispatch_impl;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty};
use rustc_span::def_id::DefId;

/// Recognizes the impl by the macro that its tokens come from, as [`is_cgp_auto_dispatch_impl`]
/// does.
#[cgp_impl(new RecognizeAutoDispatchExpansion)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> AutoDispatchImplRecognizer {
    fn is_auto_dispatch_impl(&self, impl_did: DefId) -> bool {
        is_cgp_auto_dispatch_impl(self.tcx(), impl_did)
    }
}

/// Reads the kind of the compiler's type.
#[cgp_impl(new ReadBuiltInKind)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> BuiltInTypeRecognizer {
    fn is_built_in_type(&self, ty: Ty) -> bool {
        !matches!(ty.kind(), ty::Adt(..) | ty::Param(_) | ty::Alias(..))
    }
}
