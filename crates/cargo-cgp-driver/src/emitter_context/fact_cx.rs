//! The context over which a stage's decision asks the compiler: its provider, and the wiring of the
//! facts that the readers of the classes of mistakes answer, those in [`detect`](crate::detect) and
//! those of the classes' crates. The resolver's modules wire the others.

use cargo_cgp_body_mistakes::{
    ErrorCallListerComponent, ErrorTraitRecognizerComponent, FormattingCheckerComponent,
    LogFieldListerComponent, LogKeyListerComponent, LogValueCheckerComponent,
    MatchedErrorReaderComponent, QuestionMarkListerComponent, RaisedSourceListerComponent,
    ReturnedErrorReaderComponent, WrittenAliasReaderComponent,
};
use cargo_cgp_builder_mistakes::{CompositeImplRecognizerComponent, OutputTraitListerComponent};
use cargo_cgp_check_tables::{
    CheckImplFinderComponent, CheckImplReaderComponent, ParameterizedComponentRecognizerComponent,
    PassingParamsListerComponent, TableCheckRecognizerComponent,
};
use cargo_cgp_dispatch_overlaps::WalkBoundRecognizerComponent;
use cargo_cgp_entry_generics::{
    EntryTraitReaderComponent, ImplParamListerComponent, LifetimeEraserComponent,
    NamedParamListerComponent, OwnNameNamespaceDescriberComponent, ParamBoundListerComponent,
    ParamImplListerComponent, ParamReplacerComponent,
};
use cargo_cgp_facts::MisusedDependencyRecognizerComponent;
use cargo_cgp_getters::{CopiedReturnListerComponent, CopyCheckerComponent};
use cargo_cgp_rejected_derives::LocalEnumListerComponent;
use cargo_cgp_rustc_body_mistakes::{
    AskSolverForFormatting, AskSolverForLogValue, ReadAliasKind, ReadLogKeyConsts,
    ReadLogValueCasts, ReadMatchOverCall, ReadQualifiedCalls, ReadRaiseClauses,
    ReadSignatureOutput, ReadTryDesugarings, RecognizeErrorTraitByCrate,
};
use cargo_cgp_rustc_builder_mistakes::{ReadProjectionClauses, RecognizeBuilderExpansion};
use cargo_cgp_rustc_check_tables::{
    CountConsumerGenerics, FindCheckImplBySelfTy, MatchProviderImpls, ReadCheckSupertrait,
    RecognizeCheckMacroDefinition,
};
use cargo_cgp_rustc_dispatch_overlaps::ReadWalkClauses;
use cargo_cgp_rustc_entry_generics::{
    DescribeLookupTraitTrimmed, EraseRegions, InstantiateParam, ListImplsDeclaringParam,
    ReadImplGenerics, ReadParamBounds, RecognizeEntryTraits, WalkForParams,
};
use cargo_cgp_rustc_getters::{AskSolverForCopy, ReadCopyCallsFromHir};
use cargo_cgp_rustc_rejected_derives::ScanLocalEnums;
use cargo_cgp_rustc_trait_misuse::{
    CountOwnTypeParams, ReadContextImpls, ReadImplsForType, ReadMisusedDependency,
    SearchMarkerImpls,
};
use cargo_cgp_rustc_undeclared_traits::{
    FindAmongImplGenerics, PrintTraitRefTrimmed, ReadReceiverBinding, RecognizeBlanketByImpls,
    SearchTraitFunctions, UnifyCallWithSignature,
};
use cargo_cgp_rustc_wiring_conflicts::{
    CompareKeysByUnifying, DescribeLookupTrait, ListOrphanImpls, ReadTriggerOfTableParam,
    RecognizeByMacroDefinition, RecognizeIsProviderFor,
};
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
    BlanketTraitRecognizerComponent, FixedArgumentReaderComponent, ImplParamFinderComponent,
    ReceiverTypeReaderComponent, TraitBoundPrinterComponent, TraitFunctionListerComponent,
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
use rustc_middle::ty::TyCtxt;

use crate::detect::{
    CompareSourceFiles, CountPathsInModules, FindConsumerOfMarker, FindFirstUse, ListImplementors,
    PrintAsCompiler, PrintBoundOnSelf, ReadAssociatedItems, ReadBlanketImpls, ReadHeaderFromHir,
    ReadImplsWithContextParam, ReadMethodsAround, ReadOwnGenerics, ReadSlotsFromHir,
    ReadSourceBefore, ReadTextBeforeImpl, ReadTraitClauses, ReadUseItems, SearchDefinitions,
    SearchProviderTraits, SearchTraits,
};
use crate::resolve::RustcCx;
use crate::resolve::cache::RustcCache;

/// Builds a [`RustcCx`] over the compiler handle and the cache that the emitter's context keeps.
#[cgp_impl(new BuildRustcCx)]
impl<'a, 'tcx> FactCxBuilder<'a, TyCtxt<'tcx>> {
    type FactCx = RustcCx<'a, 'tcx>;

    fn fact_cx(
        &'a self,
        #[implicit] resolve_cache: &'a RustcCache,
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
        ParamImplListerComponent: ListImplsDeclaringParam,
        ParamBoundListerComponent: ReadParamBounds,
        ImplParamListerComponent: ReadImplGenerics,
        NamedParamListerComponent: WalkForParams,
        ParamReplacerComponent: InstantiateParam,
        EntryTraitReaderComponent: RecognizeEntryTraits,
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
        CopiedReturnListerComponent: ReadCopyCallsFromHir,
        CopyCheckerComponent: AskSolverForCopy,
        CompositeImplRecognizerComponent: RecognizeBuilderExpansion,
        OutputTraitListerComponent: ReadProjectionClauses,
        LocalEnumListerComponent: ScanLocalEnums,
        WalkBoundRecognizerComponent: ReadWalkClauses,
        QuestionMarkListerComponent: ReadTryDesugarings,
        ErrorCallListerComponent: ReadQualifiedCalls,
        MatchedErrorReaderComponent: ReadMatchOverCall,
        ReturnedErrorReaderComponent: ReadSignatureOutput,
        ErrorTraitRecognizerComponent: RecognizeErrorTraitByCrate,
        RaisedSourceListerComponent: ReadRaiseClauses,
        LogFieldListerComponent: ReadLogValueCasts,
        LogKeyListerComponent: ReadLogKeyConsts,
        LogValueCheckerComponent: AskSolverForLogValue,
        FormattingCheckerComponent: AskSolverForFormatting,
        WrittenAliasReaderComponent: ReadAliasKind,
        ReceiverTypeReaderComponent: ReadReceiverBinding,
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
        ParamImplListerComponent,
        ParamBoundListerComponent,
        ImplParamListerComponent,
        NamedParamListerComponent,
        ParamReplacerComponent,
        EntryTraitReaderComponent,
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
        CopiedReturnListerComponent,
        CopyCheckerComponent,
        CompositeImplRecognizerComponent,
        OutputTraitListerComponent,
        LocalEnumListerComponent,
        WalkBoundRecognizerComponent,
        QuestionMarkListerComponent,
        ErrorCallListerComponent,
        MatchedErrorReaderComponent,
        ReturnedErrorReaderComponent,
        ErrorTraitRecognizerComponent,
        RaisedSourceListerComponent,
        LogFieldListerComponent,
        LogKeyListerComponent,
        LogValueCheckerComponent,
        FormattingCheckerComponent,
        WrittenAliasReaderComponent,
        ReceiverTypeReaderComponent,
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
