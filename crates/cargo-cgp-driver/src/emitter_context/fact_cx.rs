//! The context over which a stage's decision asks the compiler: its provider, and the wiring of the
//! facts that the class detectors read. The resolver's modules wire the others.

use cargo_cgp_check_tables::{
    CheckImplFinderComponent, CheckImplReaderComponent, LifetimeTyPrinterComponent,
    ParameterizedComponentRecognizerComponent, PassingParamsListerComponent,
    TableCheckRecognizerComponent,
};
use cargo_cgp_entry_generics::{
    EntryTraitReaderComponent, ImplParamListerComponent, LifetimeEraserComponent,
    NamedParamListerComponent, OwnNameNamespaceDescriberComponent, ParamBoundListerComponent,
    ParamImplListerComponent, ParamReplacerComponent, RedirectRecognizerComponent,
};
use cargo_cgp_facts::MisusedDependencyRecognizerComponent;
use cargo_cgp_stage::{FactCxBuilder, FactCxBuilderComponent};
use cargo_cgp_trait_misuse::{
    ContextImplListerComponent, MissingMarkerRecognizerComponent, TypeImplListerComponent,
    TypeParamCounterComponent,
};
use cargo_cgp_undeclared_requirements::{
    AssociatedItemListerComponent, BlanketImplListerComponent, ContextBoundPrinterComponent,
    ContextParamImplListerComponent, MethodOwnerListerComponent, PrecedingTextReaderComponent,
    TraitRequirementListerComponent, TraitSearcherComponent,
};
use cargo_cgp_undeclared_traits::{
    BlanketTraitRecognizerComponent, BodyCallListerComponent, BoundedTypeListerComponent,
    CallTypeProviderComponent, FixedArgumentReaderComponent, ImplParamFinderComponent,
    ReceiverTypeReaderComponent, TraitBoundPrinterComponent, TraitFunctionListerComponent,
    TypeParamNamerComponent,
};
use cargo_cgp_wiring_conflicts::{
    CgpMacroSpanRecognizerComponent, KeyComparerComponent, NamespaceDescriberComponent,
    OrphanCandidateListerComponent, OrphanTriggerReaderComponent,
    ProviderMarkerRecognizerComponent,
};
use cargo_cgp_wiring_names::{
    AttributeReaderComponent, ComponentListerComponent, EditablePlaceRecognizerComponent,
    ImportPathCounterComponent, KeyedConsumerFinderComponent, NameSlotListerComponent,
    NamedDefinitionFinderComponent, ParamNameListerComponent, ProviderHeaderFinderComponent,
    ProviderNameListerComponent, RequirementPrinterComponent, ScopeReaderComponent,
    UsePlaceFinderComponent,
};
use cgp::prelude::*;
use rustc_hir::HirId;
use rustc_middle::ty::TyCtxt;

use crate::detect::{
    CompareKeysByUnifying, CompareSourceFiles, CountConsumerGenerics, CountOwnTypeParams,
    CountPathsInModules, DescribeLookupTrait, DescribeLookupTraitTrimmed, EraseRegions,
    FindAmongImplGenerics, FindCheckImplBySelfTy, FindConsumerOfMarker, FindFirstUse,
    InstantiateParam, ListImplementors, ListImplsDeclaringParam, ListOrphanImpls,
    MatchProviderImpls, NameParamByKind, PrintAsCompiler, PrintBoundOnSelf, PrintTraitRefTrimmed,
    PrintTyUnerased, ReadAssociatedItems, ReadBlanketImpls, ReadCallsFromHir, ReadCheckSupertrait,
    ReadContextImpls, ReadHeaderFromHir, ReadImplClauses, ReadImplGenerics, ReadImplsForType,
    ReadImplsWithContextParam, ReadMethodsAround, ReadMisusedDependency, ReadOwnGenerics,
    ReadParamBounds, ReadReceiverBinding, ReadSlotsFromHir, ReadSourceBefore, ReadTextBeforeImpl,
    ReadTraitClauses, ReadTriggerOfTableParam, ReadUseItems, RecognizeBlanketByImpls,
    RecognizeByMacroDefinition, RecognizeCheckMacroDefinition, RecognizeEntryTraits,
    RecognizeIsProviderFor, RecognizeRedirectLookup, SearchDefinitions, SearchMarkerImpls,
    SearchProviderTraits, SearchTraitFunctions, SearchTraits, UnifyCallWithSignature,
    WalkForParams,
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
        ProviderMarkerRecognizerComponent: RecognizeIsProviderFor,
        NamespaceDescriberComponent: DescribeLookupTrait,
        KeyComparerComponent: CompareKeysByUnifying,
        CheckImplFinderComponent: FindCheckImplBySelfTy,
        ParameterizedComponentRecognizerComponent: CountConsumerGenerics,
        PassingParamsListerComponent: MatchProviderImpls,
        CheckImplReaderComponent: ReadCheckSupertrait,
        TableCheckRecognizerComponent: RecognizeCheckMacroDefinition,
        LifetimeTyPrinterComponent: PrintTyUnerased,
        ParamImplListerComponent: ListImplsDeclaringParam,
        ParamBoundListerComponent: ReadParamBounds,
        ImplParamListerComponent: ReadImplGenerics,
        NamedParamListerComponent: WalkForParams,
        ParamReplacerComponent: InstantiateParam,
        EntryTraitReaderComponent: RecognizeEntryTraits,
        RedirectRecognizerComponent: RecognizeRedirectLookup,
        OwnNameNamespaceDescriberComponent: DescribeLookupTraitTrimmed,
        LifetimeEraserComponent: EraseRegions,
        NameSlotListerComponent: ReadSlotsFromHir,
        ProviderHeaderFinderComponent: ReadHeaderFromHir,
        ComponentListerComponent: SearchProviderTraits,
        KeyedConsumerFinderComponent: FindConsumerOfMarker,
        NamedDefinitionFinderComponent: SearchDefinitions,
        ProviderNameListerComponent: ListImplementors,
        RequirementPrinterComponent: PrintAsCompiler,
        ParamNameListerComponent: ReadOwnGenerics,
        ScopeReaderComponent: ReadUseItems,
        ImportPathCounterComponent: CountPathsInModules,
        UsePlaceFinderComponent: FindFirstUse,
        EditablePlaceRecognizerComponent: CompareSourceFiles,
        AttributeReaderComponent: ReadTextBeforeImpl,
        ContextImplListerComponent: ReadContextImpls,
        TypeImplListerComponent: ReadImplsForType,
        TypeParamCounterComponent: CountOwnTypeParams,
        MissingMarkerRecognizerComponent: SearchMarkerImpls,
        MisusedDependencyRecognizerComponent: ReadMisusedDependency,
        CallTypeProviderComponent: UseType<HirId>,
        BodyCallListerComponent: ReadCallsFromHir,
        ReceiverTypeReaderComponent: ReadReceiverBinding,
        BoundedTypeListerComponent: ReadImplClauses,
        TypeParamNamerComponent: NameParamByKind,
        ImplParamFinderComponent: FindAmongImplGenerics,
        BlanketTraitRecognizerComponent: RecognizeBlanketByImpls,
        TraitFunctionListerComponent: SearchTraitFunctions,
        FixedArgumentReaderComponent: UnifyCallWithSignature,
        TraitBoundPrinterComponent: PrintTraitRefTrimmed,
        ContextParamImplListerComponent: ReadImplsWithContextParam,
        TraitRequirementListerComponent: ReadTraitClauses,
        ContextBoundPrinterComponent: PrintBoundOnSelf,
        MethodOwnerListerComponent: ReadMethodsAround,
        BlanketImplListerComponent: ReadBlanketImpls,
        AssociatedItemListerComponent: ReadAssociatedItems,
        TraitSearcherComponent: SearchTraits,
        PrecedingTextReaderComponent: ReadSourceBefore,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        OrphanCandidateListerComponent,
        OrphanTriggerReaderComponent,
        CgpMacroSpanRecognizerComponent,
        ProviderMarkerRecognizerComponent,
        NamespaceDescriberComponent,
        KeyComparerComponent,
        CheckImplFinderComponent,
        ParameterizedComponentRecognizerComponent,
        PassingParamsListerComponent,
        CheckImplReaderComponent,
        TableCheckRecognizerComponent,
        LifetimeTyPrinterComponent,
        ParamImplListerComponent,
        ParamBoundListerComponent,
        ImplParamListerComponent,
        NamedParamListerComponent,
        ParamReplacerComponent,
        EntryTraitReaderComponent,
        RedirectRecognizerComponent,
        OwnNameNamespaceDescriberComponent,
        LifetimeEraserComponent,
        NameSlotListerComponent,
        ProviderHeaderFinderComponent,
        ComponentListerComponent,
        KeyedConsumerFinderComponent,
        NamedDefinitionFinderComponent,
        ProviderNameListerComponent,
        RequirementPrinterComponent,
        ParamNameListerComponent,
        ScopeReaderComponent,
        ImportPathCounterComponent,
        UsePlaceFinderComponent,
        EditablePlaceRecognizerComponent,
        AttributeReaderComponent,
        ContextImplListerComponent,
        TypeImplListerComponent,
        TypeParamCounterComponent,
        MissingMarkerRecognizerComponent,
        MisusedDependencyRecognizerComponent,
        CallTypeProviderComponent,
        BodyCallListerComponent,
        ReceiverTypeReaderComponent,
        BoundedTypeListerComponent,
        TypeParamNamerComponent,
        ImplParamFinderComponent,
        BlanketTraitRecognizerComponent,
        TraitFunctionListerComponent,
        FixedArgumentReaderComponent,
        TraitBoundPrinterComponent,
        ContextParamImplListerComponent,
        TraitRequirementListerComponent,
        ContextBoundPrinterComponent,
        MethodOwnerListerComponent,
        BlanketImplListerComponent,
        AssociatedItemListerComponent,
        TraitSearcherComponent,
        PrecedingTextReaderComponent,
    }
}
