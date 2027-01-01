//! The wiring, on the compiler's context, of the facts that the decisions on each class of mistake
//! ask, and the check that the context words a class. The passes over name resolution's errors
//! reach no context of the emitter, so they word what they find through this one.

use cargo_cgp_body_mistakes::{
    ErrorCallListerComponent, ErrorTraitRecognizerComponent, FormattingCheckerComponent,
    LifetimeNamerComponent, LogCallListerComponent, LogValueCheckerComponent,
    MatchedErrorReaderComponent, QuestionMarkListerComponent, RaisedSourceListerComponent,
    ReturnedErrorReaderComponent, WrittenAliasReaderComponent,
};
use cargo_cgp_builder_mistakes::{CompositeImplRecognizerComponent, OutputBoundListerComponent};
use cargo_cgp_check_tables::{
    CheckImplFinderComponent, CheckImplReaderComponent, ParameterizedComponentRecognizerComponent,
    PassingParamsListerComponent, RepeatedWiringRecognizerComponent, UnitParamsRecognizerComponent,
    WiredCheckRecognizerComponent,
};
use cargo_cgp_dispatch_overlaps::{
    AutoDispatchImplRecognizerComponent, BuiltInTypeRecognizerComponent,
};
use cargo_cgp_entry_generics::{
    EntryTraitReaderComponent, ImplParamListerComponent, NamedParamListerComponent,
    OwnNameNamespaceDescriberComponent, ParamBoundListerComponent, ParamImplListerComponent,
    ParamReplacerComponent, StatementTypeReaderComponent,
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
use cargo_cgp_rustc_body_mistakes::BodyMistakeReaders;
use cargo_cgp_rustc_builder_mistakes::BuilderMistakeReaders;
use cargo_cgp_rustc_check_tables::CheckTableReaders;
use cargo_cgp_rustc_dispatch_overlaps::DispatchOverlapReaders;
use cargo_cgp_rustc_entry_generics::EntryGenericReaders;
use cargo_cgp_rustc_getters::GetterReaders;
use cargo_cgp_rustc_module_types::ModuleTypeReaders;
use cargo_cgp_rustc_rejected_derives::ScanLocalEnums;
use cargo_cgp_rustc_trait_misuse::{ReadMisusedDependency, TraitMisuseReaders};
use cargo_cgp_rustc_undeclared_requirements::UndeclaredRequirementReaders;
use cargo_cgp_rustc_undeclared_traits::UndeclaredTraitReaders;
use cargo_cgp_rustc_wiring_conflicts::WiringConflictReaders;
use cargo_cgp_rustc_wiring_names::WiringNameReaders;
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
    HeaderArgumentReaderComponent, HeldTypeRecognizerComponent, ImplParamFinderComponent,
    ReceiverTypeReaderComponent, TraitBoundPrinterComponent, TraitFunctionListerComponent,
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
    ShortNameListerComponent, StatementKeyListerComponent, StatementKeyRecognizerComponent,
    UnresolvedWiringName, UsePlaceFinderComponent, WrittenKeyReaderComponent,
};
use cgp::prelude::*;

use crate::RustcCx;

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        @cargo_cgp.getters: GetterReaders,
        @cargo_cgp.wiring_names: WiringNameReaders,
        @cargo_cgp.wiring_conflicts: WiringConflictReaders,
        @cargo_cgp.check_tables: CheckTableReaders,
        @cargo_cgp.entry_generics: EntryGenericReaders,
        @cargo_cgp.trait_misuse: TraitMisuseReaders,
        @cargo_cgp.builder_mistakes: BuilderMistakeReaders,
        @cargo_cgp.module_types: ModuleTypeReaders,
        @cargo_cgp.dispatch_overlaps: DispatchOverlapReaders,
        @cargo_cgp.body_mistakes: BodyMistakeReaders,
        @cargo_cgp.undeclared_traits: UndeclaredTraitReaders,
        @cargo_cgp.undeclared_requirements: UndeclaredRequirementReaders,
        MisusedDependencyRecognizerComponent: ReadMisusedDependency,
        LocalEnumListerComponent: ScanLocalEnums,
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
        UnitParamsRecognizerComponent,
        WiredCheckRecognizerComponent,
        PassingParamsListerComponent,
        CheckImplReaderComponent,
        RepeatedWiringRecognizerComponent,
        ParamImplListerComponent,
        ParamBoundListerComponent,
        ImplParamListerComponent,
        NamedParamListerComponent,
        ParamReplacerComponent,
        EntryTraitReaderComponent,
        StatementTypeReaderComponent,
        OwnNameNamespaceDescriberComponent,
        NameSlotListerComponent,
        StatementKeyListerComponent,
        StatementKeyRecognizerComponent,
        ShortNameListerComponent,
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
        HeaderArgumentReaderComponent,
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
