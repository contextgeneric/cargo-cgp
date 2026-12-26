//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    DefIdTypeProviderComponent, OwnNameKeyDescriberComponent, SpanTypeProviderComponent,
    TyTypeProviderComponent, WiringEntryListerComponent,
};
use cargo_cgp_rustc_keys::DescribeKeyTrimmed;
pub use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_wiring_conflicts::{
    CompareExpansions, CompareImplsByUnifying, CompareKeysByUnifying, DescribeLookupTrait,
    ListOrphanImpls, ReadTriggerOfTableParam, RecognizeByMacroDefinition, RecognizeIsProviderFor,
};
use cargo_cgp_rustc_wiring_entries::ListEntriesFromImpls;
use cargo_cgp_wiring_conflicts::{
    CgpMacroSpanRecognizerComponent, ImplOverlapRecognizerComponent, KeyComparerComponent,
    MacroCallComparerComponent, NamespaceDescriberComponent, OrphanCandidateListerComponent,
    OrphanTriggerReaderComponent, ProviderMarkerRecognizerComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::Span;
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
        KeyComparerComponent: CompareKeysByUnifying,
        ImplOverlapRecognizerComponent: CompareImplsByUnifying,
        MacroCallComparerComponent: CompareExpansions,
        NamespaceDescriberComponent: DescribeLookupTrait,
        OwnNameKeyDescriberComponent: DescribeKeyTrimmed,
        ProviderMarkerRecognizerComponent: RecognizeIsProviderFor,
        WiringEntryListerComponent: ListEntriesFromImpls,
        SpanTypeProviderComponent: UseType<Span>,
        OrphanCandidateListerComponent: ListOrphanImpls,
        OrphanTriggerReaderComponent: ReadTriggerOfTableParam,
        CgpMacroSpanRecognizerComponent: RecognizeByMacroDefinition,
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
