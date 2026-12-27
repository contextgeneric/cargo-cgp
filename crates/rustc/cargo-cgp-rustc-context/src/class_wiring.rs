//! The wiring, on the compiler's context, of the facts that the decisions on each class of mistake
//! ask, and of the providers that word a class. The passes over name resolution's errors reach no
//! context of the emitter, so they word what they find through this one.

use cargo_cgp_body_mistakes::{
    ErrorCallListerComponent, ErrorTraitRecognizerComponent, FormattingCheckerComponent,
    LifetimeNamerComponent, LogCallListerComponent, LogValueCheckerComponent,
    MatchedErrorReaderComponent, QuestionMarkListerComponent, RaisedSourceListerComponent,
    ReturnedErrorReaderComponent, WrittenAliasReaderComponent,
};
use cargo_cgp_builder_mistakes::{CompositeImplRecognizerComponent, OutputBoundListerComponent};
use cargo_cgp_check_tables::{
    CheckImplFinderComponent, CheckImplReaderComponent, ParameterizedComponentRecognizerComponent,
    PassingParamsListerComponent, RepeatedWiringRecognizerComponent,
};
use cargo_cgp_dispatch_overlaps::{
    AutoDispatchImplRecognizerComponent, BuiltInTypeRecognizerComponent,
};
use cargo_cgp_entry_generics::{
    EntryTraitReaderComponent, ImplParamListerComponent, NamedParamListerComponent,
    OwnNameNamespaceDescriberComponent, ParamBoundListerComponent, ParamImplListerComponent,
    ParamReplacerComponent,
};
use cargo_cgp_facts::MisusedDependencyRecognizerComponent;
use cargo_cgp_getters::{
    CopiedReturnListerComponent, MethodParamListerComponent, ReturnCopyCheckerComponent,
};
use cargo_cgp_module_types::{
    AliasUseFinderComponent, DefinitionContextReaderComponent, ModuleAliasReaderComponent,
    ModuleTypeListerComponent,
};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent};
use cargo_cgp_rejected_derives::LocalEnumListerComponent;
use cargo_cgp_rustc_body_mistakes::{
    AskSolverForFormatting, AskSolverForLogValue, NameErasedLifetimes, ReadAliasKind, ReadLogCalls,
    ReadMatchOfError, ReadQualifiedCalls, ReadRaiseClauses, ReadSignatureOutput,
    ReadTryDesugarings, RecognizeErrorTraitByCrate,
};
use cargo_cgp_rustc_builder_mistakes::{ReadProjectionClauses, RecognizeBuilderExpansion};
use cargo_cgp_rustc_check_tables::{
    CountConsumerGenerics, CountEntriesOfCheck, FindCheckImplBySelfTy, MatchProviderImpls,
    ReadCheckSupertrait,
};
use cargo_cgp_rustc_dispatch_overlaps::{ReadBuiltInKind, RecognizeAutoDispatchExpansion};
use cargo_cgp_rustc_entry_generics::{
    DescribeLookupTraitTrimmed, InstantiateParam, ListImplsDeclaringParam, ReadImplGenerics,
    ReadParamBounds, RecognizeEntryTraits, WalkForParams,
};
use cargo_cgp_rustc_getters::{AskSolverForReturn, ReadCopyCallsFromHir, ReadParamsOfSignature};
use cargo_cgp_rustc_module_types::{
    ReadAliasOfModule, ReadAliasPaths, ReadImplHeader, ScanModuleTraits,
};
use cargo_cgp_rustc_rejected_derives::ScanLocalEnums;
use cargo_cgp_rustc_trait_misuse::{
    CountOwnTypeParams, ReadContextImpls, ReadImplsForType, ReadMisusedDependency,
    SearchMarkerImpls,
};
use cargo_cgp_rustc_undeclared_requirements::{
    CheckTraitAndLifetimes, PrintBoundOnSelf, PrintBoundsAsErrors, ReadAssociatedTypes,
    ReadBlanketImpls, ReadImplsWithContextParam, ReadItemsAround, ReadResolvedPaths,
    ReadSourceBefore, ReadTraitClauses, ReadUnresolvedTypes, SearchTraits, WalkBoundArguments,
};
use cargo_cgp_rustc_undeclared_traits::{
    FindAmongImplGenerics, PrintTraitRefTrimmed, ReadReceiverBinding, ReadTraitsInScope,
    RecognizeBlanketByImpls, SearchTraitFunctions, SearchTypeArguments, UnifyCallWithSignature,
};
use cargo_cgp_rustc_wiring_conflicts::{
    CompareExpansions, CompareImplsByUnifying, CompareKeysByUnifying, DescribeLookupTrait,
    ListOrphanImpls, ReadTriggerOfTableParam, RecognizeByMacroDefinition, RecognizeIsProviderFor,
};
use cargo_cgp_rustc_wiring_names::{
    CompareEntries, CompareSourceFiles, CountPathsInModules, FindConsumerOfMarker, FindFirstUse,
    ListImplementors, PrintAsCompiler, ReadHeaderFromHir, ReadKeyFromSource, ReadMarkerImplBeside,
    ReadOwnGenerics, ReadSlotsFromHir, ReadTextBeforeImpl, ReadUseItems, SearchDefiningCrate,
    SearchDefinitions, SearchProviderTraits,
};
use cargo_cgp_trait_misuse::{
    ContextImplListerComponent, MissingMarkerRecognizerComponent, TypeImplListerComponent,
    TypeParamCounterComponent,
};
use cargo_cgp_undeclared_requirements::{
    AssociatedTypeListerComponent, BareTypeListerComponent, BlanketImplListerComponent,
    BoundDeclarationCheckerComponent, ContextBoundPrinterComponent,
    ContextParamImplListerComponent, ErrorBoundPrinterComponent, ItemsAroundListerComponent,
    NamedItemListerComponent, PathTraitReaderComponent, PrecedingTextReaderComponent,
    TraitRequirementListerComponent, TraitSearcherComponent,
};
use cargo_cgp_undeclared_traits::{
    BlanketTraitRecognizerComponent, CallScopeReaderComponent, FixedArgumentReaderComponent,
    HeldTypeRecognizerComponent, ImplParamFinderComponent, ReceiverTypeReaderComponent,
    TraitBoundPrinterComponent, TraitFunctionListerComponent,
};
use cargo_cgp_wiring_conflicts::{
    CgpMacroSpanRecognizerComponent, ImplOverlapRecognizerComponent, KeyComparerComponent,
    MacroCallComparerComponent, NamespaceDescriberComponent, OrphanCandidateListerComponent,
    OrphanTriggerReaderComponent, ProviderMarkerRecognizerComponent,
};
use cargo_cgp_wiring_names::{
    AttributeReaderComponent, ComponentListerComponent, EditablePlaceRecognizerComponent,
    HidingCrateFinderComponent, ImportPathCounterComponent, KeyedConsumerFinderComponent,
    MarkedKeyReaderComponent, NameSlotListerComponent, NamedDefinitionFinderComponent,
    OtherEntryFinderComponent, ParamNameListerComponent, ProviderHeaderFinderComponent,
    ProviderNameListerComponent, RequirementPrinterComponent, ScopeReaderComponent,
    UnresolvedWiringName, UsePlaceFinderComponent, WrittenKeyReaderComponent,
};
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;

use crate::RustcCx;

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        OrphanCandidateListerComponent: ListOrphanImpls,
        OrphanTriggerReaderComponent: ReadTriggerOfTableParam,
        CgpMacroSpanRecognizerComponent: RecognizeByMacroDefinition,
        ProviderMarkerRecognizerComponent: RecognizeIsProviderFor,
        NamespaceDescriberComponent: DescribeLookupTrait,
        KeyComparerComponent: CompareKeysByUnifying,
        ImplOverlapRecognizerComponent: CompareImplsByUnifying,
        MacroCallComparerComponent: CompareExpansions,
        CheckImplFinderComponent: FindCheckImplBySelfTy,
        ParameterizedComponentRecognizerComponent: CountConsumerGenerics,
        PassingParamsListerComponent: MatchProviderImpls,
        CheckImplReaderComponent: ReadCheckSupertrait,
        RepeatedWiringRecognizerComponent: CountEntriesOfCheck,
        ParamImplListerComponent: ListImplsDeclaringParam,
        ParamBoundListerComponent: ReadParamBounds,
        ImplParamListerComponent: ReadImplGenerics,
        NamedParamListerComponent: WalkForParams,
        ParamReplacerComponent: InstantiateParam,
        EntryTraitReaderComponent: RecognizeEntryTraits,
        OwnNameNamespaceDescriberComponent: DescribeLookupTraitTrimmed,
        NameSlotListerComponent: ReadSlotsFromHir,
        WrittenKeyReaderComponent: ReadKeyFromSource,
        OtherEntryFinderComponent: CompareEntries,
        ProviderHeaderFinderComponent: ReadHeaderFromHir,
        MarkedKeyReaderComponent: ReadMarkerImplBeside,
        ComponentListerComponent: SearchProviderTraits,
        KeyedConsumerFinderComponent: FindConsumerOfMarker,
        NamedDefinitionFinderComponent: SearchDefinitions,
        ProviderNameListerComponent: ListImplementors,
        RequirementPrinterComponent: PrintAsCompiler,
        ParamNameListerComponent: ReadOwnGenerics,
        ScopeReaderComponent: ReadUseItems,
        HidingCrateFinderComponent: SearchDefiningCrate,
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
        ReturnCopyCheckerComponent: AskSolverForReturn,
        MethodParamListerComponent: ReadParamsOfSignature,
        CompositeImplRecognizerComponent: RecognizeBuilderExpansion,
        OutputBoundListerComponent: ReadProjectionClauses,
        LocalEnumListerComponent: ScanLocalEnums,
        ModuleTypeListerComponent: ScanModuleTraits,
        ModuleAliasReaderComponent: ReadAliasOfModule,
        AliasUseFinderComponent: ReadAliasPaths,
        DefinitionContextReaderComponent: ReadImplHeader,
        AutoDispatchImplRecognizerComponent: RecognizeAutoDispatchExpansion,
        BuiltInTypeRecognizerComponent: ReadBuiltInKind,
        QuestionMarkListerComponent: ReadTryDesugarings,
        ErrorCallListerComponent: ReadQualifiedCalls,
        MatchedErrorReaderComponent: ReadMatchOfError,
        ReturnedErrorReaderComponent: ReadSignatureOutput,
        ErrorTraitRecognizerComponent: RecognizeErrorTraitByCrate,
        RaisedSourceListerComponent: ReadRaiseClauses,
        LifetimeNamerComponent: NameErasedLifetimes,
        LogCallListerComponent: ReadLogCalls,
        LogValueCheckerComponent: AskSolverForLogValue,
        FormattingCheckerComponent: AskSolverForFormatting,
        WrittenAliasReaderComponent: ReadAliasKind,
        ReceiverTypeReaderComponent: ReadReceiverBinding,
        ImplParamFinderComponent: FindAmongImplGenerics,
        HeldTypeRecognizerComponent: SearchTypeArguments,
        BlanketTraitRecognizerComponent: RecognizeBlanketByImpls,
        TraitFunctionListerComponent: SearchTraitFunctions,
        CallScopeReaderComponent: ReadTraitsInScope,
        FixedArgumentReaderComponent: UnifyCallWithSignature,
        TraitBoundPrinterComponent: PrintTraitRefTrimmed,
        ContextParamImplListerComponent: ReadImplsWithContextParam,
        TraitRequirementListerComponent: ReadTraitClauses,
        ContextBoundPrinterComponent: PrintBoundOnSelf,
        BoundDeclarationCheckerComponent: CheckTraitAndLifetimes,
        NamedItemListerComponent: WalkBoundArguments,
        ErrorBoundPrinterComponent: PrintBoundsAsErrors,
        ItemsAroundListerComponent: ReadItemsAround,
        BlanketImplListerComponent: ReadBlanketImpls,
        AssociatedTypeListerComponent: ReadAssociatedTypes,
        BareTypeListerComponent: ReadUnresolvedTypes,
        TraitSearcherComponent: SearchTraits,
        PathTraitReaderComponent: ReadResolvedPaths,
        PrecedingTextReaderComponent: ReadSourceBefore,
        [ClassHelperComponent, ClassPlannerComponent]: SharedWordings,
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
        ImplOverlapRecognizerComponent,
        MacroCallComparerComponent,
        CheckImplFinderComponent,
        ParameterizedComponentRecognizerComponent,
        PassingParamsListerComponent,
        CheckImplReaderComponent,
        RepeatedWiringRecognizerComponent,
        ParamImplListerComponent,
        ParamBoundListerComponent,
        ImplParamListerComponent,
        NamedParamListerComponent,
        ParamReplacerComponent,
        EntryTraitReaderComponent,
        OwnNameNamespaceDescriberComponent,
        NameSlotListerComponent,
        WrittenKeyReaderComponent,
        OtherEntryFinderComponent,
        ProviderHeaderFinderComponent,
        MarkedKeyReaderComponent,
        ComponentListerComponent,
        KeyedConsumerFinderComponent,
        NamedDefinitionFinderComponent,
        ProviderNameListerComponent,
        RequirementPrinterComponent,
        ParamNameListerComponent,
        ScopeReaderComponent,
        HidingCrateFinderComponent,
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
        ReturnCopyCheckerComponent,
        MethodParamListerComponent,
        CompositeImplRecognizerComponent,
        OutputBoundListerComponent,
        LocalEnumListerComponent,
        ModuleTypeListerComponent,
        ModuleAliasReaderComponent,
        AliasUseFinderComponent,
        DefinitionContextReaderComponent,
        AutoDispatchImplRecognizerComponent,
        BuiltInTypeRecognizerComponent,
        QuestionMarkListerComponent,
        ErrorCallListerComponent,
        MatchedErrorReaderComponent,
        ReturnedErrorReaderComponent,
        ErrorTraitRecognizerComponent,
        RaisedSourceListerComponent,
        LifetimeNamerComponent,
        LogCallListerComponent,
        LogValueCheckerComponent,
        FormattingCheckerComponent,
        WrittenAliasReaderComponent,
        ReceiverTypeReaderComponent,
        ImplParamFinderComponent,
        HeldTypeRecognizerComponent,
        BlanketTraitRecognizerComponent,
        TraitFunctionListerComponent,
        CallScopeReaderComponent,
        FixedArgumentReaderComponent,
        TraitBoundPrinterComponent,
        ContextParamImplListerComponent,
        TraitRequirementListerComponent,
        ContextBoundPrinterComponent,
        BoundDeclarationCheckerComponent,
        NamedItemListerComponent,
        ErrorBoundPrinterComponent,
        ItemsAroundListerComponent,
        BlanketImplListerComponent,
        AssociatedTypeListerComponent,
        BareTypeListerComponent,
        PathTraitReaderComponent,
        TraitSearcherComponent,
        PrecedingTextReaderComponent,
        [ClassHelperComponent, ClassPlannerComponent]: UnresolvedWiringName,
    }
}
