//! Reading from the compiler what the decision on an overlap with a dispatched trait asks.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/dispatch-overlaps.md`.

use cargo_cgp_dispatch_overlaps::{
    AutoDispatchImplRecognizer, AutoDispatchImplRecognizerComponent,
};
use cargo_cgp_facts::HasDefIdType;
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_macro_impls::is_cgp_auto_dispatch_impl;
use cgp::prelude::*;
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
