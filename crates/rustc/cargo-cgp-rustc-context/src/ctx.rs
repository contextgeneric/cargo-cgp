//! The compiler's context: the handle and the cache, with the wiring of what they answer.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/architecture.md`. The emitter reaches a
//! `TyCtxt` only inside a `ty::tls::with_opt` closure, while it keeps the cache for the whole
//! compilation. So it builds the context per diagnostic inside that closure, and the context
//! borrows the cache rather than owning it. The passes after expansion get the `TyCtxt` from the
//! compiler's callback, and build one context over a cache of their own.

use cargo_cgp_cause::{
    CauseReconcilerComponent, DataStateRecognizerComponent, FieldlessVariantNamerComponent,
    FixClearerComponent, LeafTypeProviderComponent, StepOmitterComponent,
    UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_facts::{
    AbstractTypeReaderComponent, BodyCallListerComponent, BoundPartsReaderComponent,
    BoundTypeFinderComponent, BoundedTypeListerComponent, BuilderStepMethodNamerComponent,
    BuilderStepReaderComponent, ByteRangeReaderComponent, CallTraitFinderComponent,
    CallTypeProviderComponent, ComponentKeyReaderComponent, ComponentParamsReaderComponent,
    ConsumerTraitFinderComponent, ContextParamFinderComponent, DefIdTypeProviderComponent,
    DefinitionLocatorComponent, DelegateReaderComponent, DispatchStepReaderComponent,
    DispatchWalkReaderComponent, HoldsCheckerComponent, HoldsUnderCheckerComponent,
    ImplHeaderReaderComponent, ImplObligationReaderComponent, ImportPathFinderComponent,
    ItemNamerComponent, JoinedDelegateReaderComponent, KeyDescriberComponent,
    KeyedTraitFinderComponent, LifetimeTyPrinterComponent, LocalImplListerComponent,
    LocalTypeRecognizerComponent, MacroImplRecognizerComponent, NameScopeCheckerComponent,
    NamespaceRecognizerComponent, NilRecognizerComponent, ObligationBuilderComponent,
    ObligationTypeProviderComponent, OmittedLifetimeCheckerComponent, OwnNameKeyDescriberComponent,
    OwnNameTyPrinterComponent, OwnerImplFinderComponent, ParamRecognizerComponent,
    PathSplitterComponent, ProjectionResolverComponent, ProviderContextReaderComponent,
    ProviderTraitFinderComponent, RedirectReaderComponent, RedirectRecognizerComponent,
    ScopeNamerComponent, ShortNameFinderComponent, SourceTextReaderComponent,
    SpanTypeProviderComponent, SymbolDecoderComponent, TableLookupRecognizerComponent,
    TraitNamerComponent, TraitParamListerComponent, TraitRefReaderComponent,
    TraitRefTypeProviderComponent, TyPrinterComponent, TyTypeProviderComponent, TypeNamerComponent,
    TypeParamNamerComponent, WiringEntryListerComponent,
};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_rustc_bodies::ReadCallsFromHir;
use cargo_cgp_rustc_builder_steps::{NameMethodOfStep, ReadMarkerSupertrait};
use cargo_cgp_rustc_components::{
    FindBoundTypeByKey, ReadAbstractTypeImpls, ReadConsumerBlanket, ReadProviderBlanket,
    ReadProviderGenerics, SearchConsumerBlankets, SearchProviderBlankets,
};
use cargo_cgp_rustc_dispatch_walks::{ReadFirstVariant, ReadWalkName};
use cargo_cgp_rustc_handle::{
    BindBound, FindLifetimeInParts, NameItemByDefId, NameParamByKind, NameTraitByPath,
    NameTypeByDefinition, ReadBoundParts, ReadContextArgument, ReadDefSpan, ReadRangeOfSpan,
    ReadSourceMap, ReadTraitGenerics, RecognizeParamByKind, RustcFactTypes,
};
use cargo_cgp_rustc_impls::{
    FindOwnerAmongImpls, ListImplsBySpan, ReadImplClauses, ReadImplTraitRef,
};
use cargo_cgp_rustc_import_paths::{
    ReadModuleNames, ReadScopesAround, SearchModules, SearchShortNames,
};
use cargo_cgp_rustc_keys::{
    DescribeKeyByShortestPath, DescribeKeyTrimmed, PrintErasedTy, PrintTyTrimmed, PrintTyUnerased,
    RecognizeRedirectLookup, RenderRedirectPath,
};
use cargo_cgp_rustc_macro_impls::{ReadContextParam, RecognizeByExpansion};
use cargo_cgp_rustc_method_traits::SearchTraitsWithMethod;
use cargo_cgp_rustc_namespaces::RecognizeNamespaceByImpls;
use cargo_cgp_rustc_solver::{
    AskSolver, AskSolverUnder, MatchImplHeader, NormalizeProjection, SkipObligationBinder,
};
use cargo_cgp_rustc_spine::{DecodeSymbolFromTy, RecognizeNilByDefId, SplitPathCons};
use cargo_cgp_rustc_wired_types::RecognizeLocalAdt;
use cargo_cgp_rustc_wiring_entries::{
    ListEntriesFromImpls, ReadDelegateItem, RecognizeDelegateComponent, ResolveForwarding,
};
use cargo_cgp_walk::HasResolveCache;
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;
use rustc_hir::HirId;
use rustc_middle::ty::TyCtxt;

use crate::{RustcCache, RustcWalkTypes};

/// The compiler handle and the per-compilation [`RustcCache`], threaded as one value through the
/// anchors and the walk. As a context, it merges the causes they find, and answers from the
/// compiler the facts that a decision asks for. This module wires those that the crates of readers
/// below the classifiers answer. The others are wired beside the leaf classifier, beside the walk,
/// beside the list of the anchors, and, for the readers of the classes of mistakes, in
/// `class_wiring`. The context joins `DefaultNamespace`, so where the components of a domain have a
/// prefix, one entry at that path wires the readers of the whole domain. The questions about causes
/// and classes have the path `@cargo_cgp.wording`. A reader that never needs the cache takes the
/// `TyCtxt` alone.
#[derive(Clone, Copy, HasField)]
pub struct RustcCx<'a, 'tcx> {
    /// The compiler handle, valid only inside the closure or the callback that gave it.
    pub tcx: TyCtxt<'tcx>,
    /// The resolver's cache, which the emitter keeps for the whole compilation.
    pub cache: &'a RustcCache,
}

impl HasResolveCache for RustcCx<'_, '_> {
    type CacheTypes = RustcWalkTypes;

    fn resolve_cache(&self) -> &RustcCache {
        self.cache
    }
}

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types: RustcFactTypes<'tcx>,
        @cargo_cgp.wording: SharedWordings,
        SymbolDecoderComponent: DecodeSymbolFromTy,
        PathSplitterComponent: SplitPathCons,
        NilRecognizerComponent: RecognizeNilByDefId,
        ParamRecognizerComponent: RecognizeParamByKind,
        TypeParamNamerComponent: NameParamByKind,
        OmittedLifetimeCheckerComponent: FindLifetimeInParts,
        ByteRangeReaderComponent: ReadRangeOfSpan,
        SourceTextReaderComponent: ReadSourceMap,
        ItemNamerComponent: NameItemByDefId,
        DefinitionLocatorComponent: ReadDefSpan,
        TraitParamListerComponent: ReadTraitGenerics,
        OwnNameKeyDescriberComponent: DescribeKeyTrimmed,
        OwnerImplFinderComponent: FindOwnerAmongImpls,
        WiringEntryListerComponent: ListEntriesFromImpls,
        ProviderTraitFinderComponent: ReadConsumerBlanket,
        ConsumerTraitFinderComponent: SearchConsumerBlankets,
        ComponentKeyReaderComponent: ReadProviderBlanket,
        KeyedTraitFinderComponent: SearchProviderBlankets,
        ComponentParamsReaderComponent: ReadProviderGenerics,
        AbstractTypeReaderComponent: ReadAbstractTypeImpls,
        BoundTypeFinderComponent: FindBoundTypeByKey,
        ShortNameFinderComponent: SearchShortNames,
        NamespaceRecognizerComponent: RecognizeNamespaceByImpls,
        LocalImplListerComponent: ListImplsBySpan,
        ImplHeaderReaderComponent: ReadImplTraitRef,
        BodyCallListerComponent: ReadCallsFromHir,
        CallTypeProviderComponent: UseType<HirId>,
        BoundedTypeListerComponent: ReadImplClauses,
        LifetimeTyPrinterComponent: PrintTyUnerased,
        LocalTypeRecognizerComponent: RecognizeLocalAdt,
        HoldsCheckerComponent: AskSolver,
        HoldsUnderCheckerComponent: AskSolverUnder,
        ProjectionResolverComponent: NormalizeProjection,
        TraitRefReaderComponent: SkipObligationBinder,
        BoundPartsReaderComponent: ReadBoundParts,
        ProviderContextReaderComponent: ReadContextArgument,
        ObligationBuilderComponent: BindBound,
        ImplObligationReaderComponent: MatchImplHeader,
        BuilderStepReaderComponent: ReadMarkerSupertrait,
        BuilderStepMethodNamerComponent: NameMethodOfStep,
        DispatchWalkReaderComponent: ReadWalkName,
        DispatchStepReaderComponent: ReadFirstVariant,
        DelegateReaderComponent: ReadDelegateItem,
        JoinedDelegateReaderComponent: ResolveForwarding,
        RedirectReaderComponent: RenderRedirectPath,
        RedirectRecognizerComponent: RecognizeRedirectLookup,
        TableLookupRecognizerComponent: RecognizeDelegateComponent,
        TyPrinterComponent: PrintErasedTy,
        OwnNameTyPrinterComponent: PrintTyTrimmed,
        TraitNamerComponent: NameTraitByPath,
        TypeNamerComponent: NameTypeByDefinition,
        KeyDescriberComponent: DescribeKeyByShortestPath,
        MacroImplRecognizerComponent: RecognizeByExpansion,
        ContextParamFinderComponent: ReadContextParam,
        CallTraitFinderComponent: SearchTraitsWithMethod,
        ImportPathFinderComponent: SearchModules,
        ScopeNamerComponent: ReadModuleNames,
        NameScopeCheckerComponent: ReadScopesAround,
        LeafTypeProviderComponent: UseType<Leaf>,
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
        NilRecognizerComponent,
        ParamRecognizerComponent,
        TypeParamNamerComponent,
        OmittedLifetimeCheckerComponent,
        ByteRangeReaderComponent,
        SourceTextReaderComponent,
        ItemNamerComponent,
        DefinitionLocatorComponent,
        TraitParamListerComponent,
        OwnNameKeyDescriberComponent,
        OwnerImplFinderComponent,
        ProviderTraitFinderComponent,
        ConsumerTraitFinderComponent,
        ComponentKeyReaderComponent,
        KeyedTraitFinderComponent,
        ComponentParamsReaderComponent,
        AbstractTypeReaderComponent,
        BoundTypeFinderComponent,
        ShortNameFinderComponent,
        NamespaceRecognizerComponent,
        LocalImplListerComponent,
        ImplHeaderReaderComponent,
        BodyCallListerComponent,
        CallTypeProviderComponent,
        BoundedTypeListerComponent,
        LifetimeTyPrinterComponent,
        LocalTypeRecognizerComponent,
        HoldsCheckerComponent,
        HoldsUnderCheckerComponent,
        ProjectionResolverComponent,
        TraitRefReaderComponent,
        BoundPartsReaderComponent,
        ProviderContextReaderComponent,
        ObligationBuilderComponent,
        ImplObligationReaderComponent,
        BuilderStepReaderComponent,
        BuilderStepMethodNamerComponent,
        DispatchWalkReaderComponent,
        DispatchStepReaderComponent,
        DelegateReaderComponent,
        JoinedDelegateReaderComponent,
        RedirectReaderComponent,
        RedirectRecognizerComponent,
        TableLookupRecognizerComponent,
        TyPrinterComponent,
        OwnNameTyPrinterComponent,
        TraitNamerComponent,
        TypeNamerComponent,
        KeyDescriberComponent,
        MacroImplRecognizerComponent,
        ContextParamFinderComponent,
        CallTraitFinderComponent,
        ImportPathFinderComponent,
        ScopeNamerComponent,
        NameScopeCheckerComponent,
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
