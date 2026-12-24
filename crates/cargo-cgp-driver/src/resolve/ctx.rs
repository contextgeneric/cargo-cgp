//! The compiler's context: the handle and the cache, with the wiring of what they answer.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/architecture.md`. A `TyCtxt` exists only
//! inside the emitter's `ty::tls::with_opt` closure, while the cache lives on the emitter for the
//! whole compilation, so the context is built per diagnostic inside that closure and borrows the
//! cache rather than owning it.

use cargo_cgp_cause::{
    CauseReconcilerComponent, DataStateRecognizerComponent, FieldlessVariantNamerComponent,
    FixClearerComponent, LeafTypeProviderComponent, StepOmitterComponent,
    UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_facts::{
    ByteRangeReaderComponent, DefIdTypeProviderComponent, ItemNamerComponent,
    ObligationTypeProviderComponent, OwnNameKeyDescriberComponent, OwnerImplFinderComponent,
    PathSplitterComponent, SpanTypeProviderComponent, SymbolDecoderComponent,
    TraitRefTypeProviderComponent, TyTypeProviderComponent, WiringEntryListerComponent,
};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::resolve::cache::ResolveCache;
use crate::resolve::query::{
    DecodeSymbolFromTy, DescribeKeyTrimmed, FindOwnerAmongImpls, ListEntriesFromImpls,
    NameItemByDefId, ReadRangeOfSpan, SplitPathCons,
};

/// The compiler handle and the per-compilation [`ResolveCache`], threaded as one value through the
/// anchors and the walk. As a context, it merges the causes they find, and answers from the
/// compiler the facts that a decision asks for. Those that only one domain asks are wired beside
/// the emitter's contexts. A detector that never reads the cache takes the `TyCtxt` alone.
#[derive(Clone, Copy, HasField)]
pub struct RustcCx<'a, 'tcx> {
    /// The compiler handle, valid only inside the emitter's `ty::tls::with_opt` closure.
    pub tcx: TyCtxt<'tcx>,
    /// The cache the emitter keeps for the whole compilation.
    pub cache: &'a ResolveCache,
}

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        TyTypeProviderComponent: UseType<ty::Ty<'tcx>>,
        DefIdTypeProviderComponent: UseType<DefId>,
        SpanTypeProviderComponent: UseType<Span>,
        TraitRefTypeProviderComponent: UseType<ty::TraitRef<'tcx>>,
        ObligationTypeProviderComponent: UseType<ty::PolyTraitClause<'tcx>>,
        SymbolDecoderComponent: DecodeSymbolFromTy,
        PathSplitterComponent: SplitPathCons,
        ByteRangeReaderComponent: ReadRangeOfSpan,
        ItemNamerComponent: NameItemByDefId,
        OwnNameKeyDescriberComponent: DescribeKeyTrimmed,
        OwnerImplFinderComponent: FindOwnerAmongImpls,
        WiringEntryListerComponent: ListEntriesFromImpls,
        LeafTypeProviderComponent: UseType<Leaf>,
        [
            CauseReconcilerComponent,
            DataStateRecognizerComponent,
            FieldlessVariantNamerComponent,
            FixClearerComponent,
            StepOmitterComponent,
            UnimplementedProviderRecognizerComponent,
        ]: SharedWordings,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        TyTypeProviderComponent,
        DefIdTypeProviderComponent,
        SpanTypeProviderComponent,
        TraitRefTypeProviderComponent,
        ObligationTypeProviderComponent,
        SymbolDecoderComponent,
        PathSplitterComponent,
        ByteRangeReaderComponent,
        ItemNamerComponent,
        OwnNameKeyDescriberComponent,
        OwnerImplFinderComponent,
        WiringEntryListerComponent,
        [
            CauseReconcilerComponent,
            DataStateRecognizerComponent,
            FieldlessVariantNamerComponent,
            FixClearerComponent,
            StepOmitterComponent,
            UnimplementedProviderRecognizerComponent,
        ]: Leaf,
    }
}
