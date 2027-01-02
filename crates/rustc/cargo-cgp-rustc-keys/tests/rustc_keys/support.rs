//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    DefIdTypeProviderComponent, KeyDescriberComponent, LifetimeTyPrinterComponent,
    OwnNameKeyDescriberComponent, OwnNameTyPrinterComponent, RedirectReaderComponent,
    RedirectRecognizerComponent, TyPrinterComponent, TyTypeProviderComponent,
};
use cargo_cgp_rustc_keys::{
    DescribeKeyByShortestPath, DescribeKeyTrimmed, PrintErasedTy, PrintTyTrimmed, PrintTyUnerased,
    RecognizeRedirectLookup, RenderRedirectPath,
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
        KeyDescriberComponent: DescribeKeyByShortestPath,
        LifetimeTyPrinterComponent: PrintTyUnerased,
        OwnNameKeyDescriberComponent: DescribeKeyTrimmed,
        OwnNameTyPrinterComponent: PrintTyTrimmed,
        RedirectReaderComponent: RenderRedirectPath,
        RedirectRecognizerComponent: RecognizeRedirectLookup,
        TyPrinterComponent: PrintErasedTy,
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
