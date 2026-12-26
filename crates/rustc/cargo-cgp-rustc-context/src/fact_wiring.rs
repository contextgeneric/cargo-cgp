//! The wiring, on the compiler's context, of the facts that the leaf classifier's decisions ask.
//! The context's own module wires those that other decisions ask too.

use cargo_cgp_bounds::{
    BoundPrinterComponent, DispatchedOwnerFinderComponent, DynProviderReaderComponent,
    DynTraitRecognizerComponent,
};
use cargo_cgp_data::{
    DataBoundReaderComponent, FieldStepListerComponent, OnlyMethodNamerComponent,
    OptionalConversionFinderComponent, PartialCounterpartFinderComponent,
    RequiredStateReaderComponent, SimilarVariantFinderComponent,
};
use cargo_cgp_dispatch::{
    AutoDispatchRecognizerComponent, FirstPayloadReaderComponent, LocalPayloadRecognizerComponent,
    PayloadImplFinderComponent, SearchDispatchedOwner, UseContextRecognizerComponent,
    VariantCheckerComponent,
};
use cargo_cgp_errors::{
    FormatCheckerComponent, RaisedSourceReaderComponent, RaiserEntryReaderComponent,
};
use cargo_cgp_facts::{
    BorrowShapeReaderComponent, DataDeriveNamerComponent, DataTraitRecognizerComponent,
    DeriveCheckerComponent, FieldBoundReaderComponent, MemberNamerComponent,
    SimilarFieldFinderComponent, TyRendererComponent,
};
use cargo_cgp_fields::{
    CloneCheckerComponent, CopiedTypeReaderComponent, DeclaredFieldFinderComponent,
    DerefTargetReaderComponent, FieldOwnerFinderComponent, FieldTypeReaderComponent,
    NamedFieldsRecognizerComponent, OwnedReadReaderComponent, RequiredFieldTypeReaderComponent,
    TupleIndexNamerComponent,
};
use cargo_cgp_partial::PartialReaderComponent;
use cargo_cgp_providers::{
    AdapterReaderComponent, CoreProviderReaderComponent, ImplMatcherComponent, JudgeEachArgument,
    KeyMatcherComponent, MisdirectedImplFinderComponent, OtherArgumentsFinderComponent,
    ProvidedTraitFinderComponent, ProviderForImplFinderComponent,
    ProviderRequirementReaderComponent, ProviderSlotReaderComponent, SlotCheckerComponent,
    UnmetLookupReaderComponent, WrittenDelegateReaderComponent,
};
use cargo_cgp_rustc_borrow_shape::ReadShapeOfTy;
use cargo_cgp_rustc_bounds::{PrintFoldedBound, ReadUseDynObligation, SearchAsDynImpl};
use cargo_cgp_rustc_data::{
    CompareVariantNames, DecodeTag, FindToOptional, LookUpCounterpart, ReadDataTraitBound,
    ReadDeclaredKind, ReadRequiredMapper, SearchBuilderSteps, SearchTraitItems,
};
use cargo_cgp_rustc_data_traits::{LookUpDerive, RecognizeByFieldCrates};
use cargo_cgp_rustc_dispatch::{
    LookUpImplsOfKind, ReadFirstPayload, ReadVariantNames, RecognizeByOrphanRule,
    RecognizeByWalkImpl, RecognizeUseContextByDefId,
};
use cargo_cgp_rustc_errors::{AskSolverForFormat, ReadRaiserDelegate, ReadRaiserObligation};
use cargo_cgp_rustc_fields::{
    AskSolverForClone, CompareDeclaredNames, ReadBuilderTarget, ReadConstraintOfImpl,
    ReadCopyClause, ReadFieldDeclaration, ReadHasFieldBound, ReadOwnedGetter, ReadStructKind,
    ReadTuplePosition, SearchDerefImpls, SearchNamedFields,
};
use cargo_cgp_rustc_misdirected_impls::FindMisdirectedImpl;
use cargo_cgp_rustc_partial::ReadPresenceMarkers;
use cargo_cgp_rustc_providers::{
    AskWithProvider, CompareKeyDefinitions, MatchOneArgument, ReadAdaptingImpls, ReadDelegateBound,
    ReadIsProviderFor, ReadKnownObligation, ReadUnexpandedImpl, RecognizeByDefinition,
    SearchEveryTrait, SearchProviderForImpls,
};
use cargo_cgp_rustc_render::RenderTyWithMacros;
use cargo_cgp_rustc_wiring::{
    CompareWithoutLifetimes, ReadBoundOfJoin, ReadLookupOfBound, SearchRegistrations, SpellPathCons,
};
use cargo_cgp_wiring::{
    NamespaceJoinReaderComponent, NamespaceLookupReaderComponent, PathRendererComponent,
    RegisteredPathFinderComponent, SegmentComparerComponent,
};
use cgp::prelude::*;

use crate::RustcCx;

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        DataTraitRecognizerComponent: RecognizeByFieldCrates,
        DataDeriveNamerComponent: LookUpDerive,
        DeriveCheckerComponent: ReadDeclaredKind,
        DataBoundReaderComponent: ReadDataTraitBound,
        MemberNamerComponent: DecodeTag,
        RequiredStateReaderComponent: ReadRequiredMapper,
        FieldStepListerComponent: SearchBuilderSteps,
        SimilarVariantFinderComponent: CompareVariantNames,
        OnlyMethodNamerComponent: SearchTraitItems,
        OptionalConversionFinderComponent: FindToOptional,
        PartialCounterpartFinderComponent: LookUpCounterpart,
        BorrowShapeReaderComponent: ReadShapeOfTy,
        FieldBoundReaderComponent: ReadHasFieldBound,
        SimilarFieldFinderComponent: CompareDeclaredNames,
        NamedFieldsRecognizerComponent: ReadStructKind,
        DeclaredFieldFinderComponent: SearchNamedFields,
        FieldTypeReaderComponent: ReadFieldDeclaration,
        DerefTargetReaderComponent: SearchDerefImpls,
        FieldOwnerFinderComponent: ReadBuilderTarget,
        TupleIndexNamerComponent: ReadTuplePosition,
        RequiredFieldTypeReaderComponent: ReadConstraintOfImpl,
        OwnedReadReaderComponent: ReadOwnedGetter,
        CopiedTypeReaderComponent: ReadCopyClause,
        CloneCheckerComponent: AskSolverForClone,
        TyRendererComponent: RenderTyWithMacros,
        PartialReaderComponent: ReadPresenceMarkers,
        OtherArgumentsFinderComponent: JudgeEachArgument,
        ProviderRequirementReaderComponent: ReadIsProviderFor,
        ProviderForImplFinderComponent: SearchProviderForImpls,
        KeyMatcherComponent: CompareKeyDefinitions,
        WrittenDelegateReaderComponent: ReadUnexpandedImpl,
        ImplMatcherComponent: MatchOneArgument,
        ProviderSlotReaderComponent: ReadKnownObligation,
        AdapterReaderComponent: ReadAdaptingImpls,
        SlotCheckerComponent: AskWithProvider,
        ProvidedTraitFinderComponent: SearchEveryTrait,
        CoreProviderReaderComponent: RecognizeByDefinition,
        MisdirectedImplFinderComponent: FindMisdirectedImpl,
        UnmetLookupReaderComponent: ReadDelegateBound,
        PathRendererComponent: SpellPathCons,
        SegmentComparerComponent: CompareWithoutLifetimes,
        NamespaceJoinReaderComponent: ReadBoundOfJoin,
        RegisteredPathFinderComponent: SearchRegistrations,
        NamespaceLookupReaderComponent: ReadLookupOfBound,
        BoundPrinterComponent: PrintFoldedBound,
        DynProviderReaderComponent: ReadUseDynObligation,
        DynTraitRecognizerComponent: SearchAsDynImpl,
        DispatchedOwnerFinderComponent: SearchDispatchedOwner,
        AutoDispatchRecognizerComponent: RecognizeByWalkImpl,
        UseContextRecognizerComponent: RecognizeUseContextByDefId,
        PayloadImplFinderComponent: LookUpImplsOfKind,
        VariantCheckerComponent: ReadVariantNames,
        LocalPayloadRecognizerComponent: RecognizeByOrphanRule,
        FirstPayloadReaderComponent: ReadFirstPayload,
        RaisedSourceReaderComponent: ReadRaiserObligation,
        FormatCheckerComponent: AskSolverForFormat,
        RaiserEntryReaderComponent: ReadRaiserDelegate,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        DataTraitRecognizerComponent,
        DataDeriveNamerComponent,
        DeriveCheckerComponent,
        DataBoundReaderComponent,
        MemberNamerComponent,
        RequiredStateReaderComponent,
        FieldStepListerComponent,
        SimilarVariantFinderComponent,
        OnlyMethodNamerComponent,
        OptionalConversionFinderComponent,
        PartialCounterpartFinderComponent,
        BorrowShapeReaderComponent,
        FieldBoundReaderComponent,
        SimilarFieldFinderComponent,
        NamedFieldsRecognizerComponent,
        DeclaredFieldFinderComponent,
        FieldTypeReaderComponent,
        DerefTargetReaderComponent,
        FieldOwnerFinderComponent,
        TupleIndexNamerComponent,
        RequiredFieldTypeReaderComponent,
        OwnedReadReaderComponent,
        CopiedTypeReaderComponent,
        CloneCheckerComponent,
        TyRendererComponent,
        PartialReaderComponent,
        OtherArgumentsFinderComponent,
        ProviderRequirementReaderComponent,
        ProviderForImplFinderComponent,
        KeyMatcherComponent,
        WrittenDelegateReaderComponent,
        ImplMatcherComponent,
        ProviderSlotReaderComponent,
        AdapterReaderComponent,
        SlotCheckerComponent,
        ProvidedTraitFinderComponent,
        CoreProviderReaderComponent,
        MisdirectedImplFinderComponent,
        UnmetLookupReaderComponent,
        PathRendererComponent,
        SegmentComparerComponent,
        NamespaceJoinReaderComponent,
        RegisteredPathFinderComponent,
        NamespaceLookupReaderComponent,
        BoundPrinterComponent,
        DynProviderReaderComponent,
        DynTraitRecognizerComponent,
        DispatchedOwnerFinderComponent,
        AutoDispatchRecognizerComponent,
        UseContextRecognizerComponent,
        PayloadImplFinderComponent,
        VariantCheckerComponent,
        LocalPayloadRecognizerComponent,
        FirstPayloadReaderComponent,
        RaisedSourceReaderComponent,
        FormatCheckerComponent,
        RaiserEntryReaderComponent,
    }
}
