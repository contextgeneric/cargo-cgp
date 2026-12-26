//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_dispatch::{
    FirstPayloadReaderComponent, LocalPayloadRecognizerComponent, PayloadImplFinderComponent,
    UseContextRecognizerComponent, VariantCheckerComponent,
};
use cargo_cgp_facts::{DefIdTypeProviderComponent, TyTypeProviderComponent};
use cargo_cgp_rustc_dispatch::{
    LookUpImplsOfKind, ReadFirstPayload, ReadVariantNames, RecognizeByOrphanRule,
    RecognizeUseContextByDefId,
};
pub use cargo_cgp_rustc_testing::trait_named;
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

/// The compiler handle, as the context that the readers take it from.
#[derive(Clone, Copy, HasField)]
pub struct ReaderCx<'tcx> {
    /// The compiler handle.
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> ReaderCx<'tcx> {
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        DefIdTypeProviderComponent: UseType<DefId>,
        LocalPayloadRecognizerComponent: RecognizeByOrphanRule,
        FirstPayloadReaderComponent: ReadFirstPayload,
        PayloadImplFinderComponent: LookUpImplsOfKind,
        UseContextRecognizerComponent: RecognizeUseContextByDefId,
        VariantCheckerComponent: ReadVariantNames,
    }
}

/// Compile `items` with `alias`, the rest of a `pub type` item that is named `Subject`, and run
/// `check` with the compiler's context, the type that the alias stands for, and the alias itself.
pub fn with_subject(
    items: &str,
    alias: &str,
    check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, Ty<'tcx>, DefId) + Send,
) {
    cargo_cgp_rustc_testing::with_subject(items, alias, |tcx, ty, subject| {
        check(ReaderCx { tcx }, ty, subject);
    });
}
