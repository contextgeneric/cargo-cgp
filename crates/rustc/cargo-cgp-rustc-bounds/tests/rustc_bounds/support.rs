//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_bounds::{
    BoundPrinterComponent, DynProviderReaderComponent, DynTraitRecognizerComponent,
};
use cargo_cgp_facts::{
    ConsumerTraitFinderComponent, DefIdTypeProviderComponent, SymbolDecoderComponent,
    TraitNamerComponent, TraitRefTypeProviderComponent, TyPrinterComponent,
    TyTypeProviderComponent,
};
use cargo_cgp_partial::PartialReaderComponent;
use cargo_cgp_rustc_bounds::{PrintFoldedBound, ReadUseDynObligation, SearchAsDynImpl};
use cargo_cgp_rustc_components::SearchConsumerBlankets;
use cargo_cgp_rustc_handle::NameTraitByPath;
use cargo_cgp_rustc_keys::PrintErasedTy;
use cargo_cgp_rustc_partial::ReadPresenceMarkers;
use cargo_cgp_rustc_spine::DecodeSymbolFromTy;
pub use cargo_cgp_rustc_testing::trait_named;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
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
        TraitRefTypeProviderComponent: UseType<ty::TraitRef<'tcx>>,
        BoundPrinterComponent: PrintFoldedBound,
        ConsumerTraitFinderComponent: SearchConsumerBlankets,
        DynProviderReaderComponent: ReadUseDynObligation,
        DynTraitRecognizerComponent: SearchAsDynImpl,
        TraitNamerComponent: NameTraitByPath,
        PartialReaderComponent: ReadPresenceMarkers,
        SymbolDecoderComponent: DecodeSymbolFromTy,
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
