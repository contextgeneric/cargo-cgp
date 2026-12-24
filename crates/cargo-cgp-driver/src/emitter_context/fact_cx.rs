//! The context over which a stage's decision asks the compiler: its provider, and the wiring of the
//! facts that the class detectors read. The resolver's modules wire the others.

use cargo_cgp_check_tables::{
    CheckImplFinderComponent, ParameterizedComponentRecognizerComponent,
    PassingParamsListerComponent, SourceTextReaderComponent,
};
use cargo_cgp_entry_generics::{
    EntryTraitReaderComponent, ImplParamListerComponent, LifetimeEraserComponent,
    NamedParamListerComponent, OwnNameNamespaceDescriberComponent, ParamBoundListerComponent,
    ParamImplListerComponent, ParamReplacerComponent, RedirectRecognizerComponent,
};
use cargo_cgp_stage::{FactCxBuilder, FactCxBuilderComponent};
use cargo_cgp_wiring_conflicts::{
    CgpMacroSpanRecognizerComponent, KeyComparerComponent, LocalImplListerComponent,
    NamespaceDescriberComponent, OrphanCandidateListerComponent, OrphanTriggerReaderComponent,
    ProviderMarkerRecognizerComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;

use crate::detect::{
    CompareKeysByUnifying, CountConsumerGenerics, DescribeLookupTrait, DescribeLookupTraitTrimmed,
    EraseRegions, FindCheckImplBySelfTy, InstantiateParam, ListImplsBySpan,
    ListImplsDeclaringParam, ListOrphanImpls, MatchProviderImpls, ReadImplGenerics,
    ReadParamBounds, ReadSourceMap, ReadTriggerOfTableParam, RecognizeByMacroDefinition,
    RecognizeEntryTraits, RecognizeIsProviderFor, RecognizeRedirectLookup, WalkForParams,
};
use crate::resolve::RustcCx;
use crate::resolve::cache::ResolveCache;

/// Builds a [`RustcCx`] over the compiler handle and the cache that the emitter's context keeps.
#[cgp_impl(new BuildRustcCx)]
impl<'a, 'tcx> FactCxBuilder<'a, TyCtxt<'tcx>> {
    type FactCx = RustcCx<'a, 'tcx>;

    fn fact_cx(
        &'a self,
        #[implicit] resolve_cache: &'a ResolveCache,
        tcx: TyCtxt<'tcx>,
    ) -> RustcCx<'a, 'tcx> {
        RustcCx {
            tcx,
            cache: resolve_cache,
        }
    }
}

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        OrphanCandidateListerComponent: ListOrphanImpls,
        OrphanTriggerReaderComponent: ReadTriggerOfTableParam,
        CgpMacroSpanRecognizerComponent: RecognizeByMacroDefinition,
        LocalImplListerComponent: ListImplsBySpan,
        ProviderMarkerRecognizerComponent: RecognizeIsProviderFor,
        NamespaceDescriberComponent: DescribeLookupTrait,
        KeyComparerComponent: CompareKeysByUnifying,
        CheckImplFinderComponent: FindCheckImplBySelfTy,
        ParameterizedComponentRecognizerComponent: CountConsumerGenerics,
        PassingParamsListerComponent: MatchProviderImpls,
        SourceTextReaderComponent: ReadSourceMap,
        ParamImplListerComponent: ListImplsDeclaringParam,
        ParamBoundListerComponent: ReadParamBounds,
        ImplParamListerComponent: ReadImplGenerics,
        NamedParamListerComponent: WalkForParams,
        ParamReplacerComponent: InstantiateParam,
        EntryTraitReaderComponent: RecognizeEntryTraits,
        RedirectRecognizerComponent: RecognizeRedirectLookup,
        OwnNameNamespaceDescriberComponent: DescribeLookupTraitTrimmed,
        LifetimeEraserComponent: EraseRegions,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        OrphanCandidateListerComponent,
        OrphanTriggerReaderComponent,
        CgpMacroSpanRecognizerComponent,
        LocalImplListerComponent,
        ProviderMarkerRecognizerComponent,
        NamespaceDescriberComponent,
        KeyComparerComponent,
        CheckImplFinderComponent,
        ParameterizedComponentRecognizerComponent,
        PassingParamsListerComponent,
        SourceTextReaderComponent,
        ParamImplListerComponent,
        ParamBoundListerComponent,
        ImplParamListerComponent,
        NamedParamListerComponent,
        ParamReplacerComponent,
        EntryTraitReaderComponent,
        RedirectRecognizerComponent,
        OwnNameNamespaceDescriberComponent,
        LifetimeEraserComponent,
    }
}
