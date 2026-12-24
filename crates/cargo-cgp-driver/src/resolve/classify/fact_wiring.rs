//! The wiring, on the compiler's context, of the facts whose readers are the leaf classifier's own,
//! or the labels' and the extensible data's that it uses. The context's own module wires those that
//! the `query` layer reads.

use cargo_cgp_bounds::{
    BoundPrinterComponent, DispatchedOwnerFinderComponent, DynProviderReaderComponent,
    DynTraitRecognizerComponent,
};
use cargo_cgp_data::{
    DataBoundReaderComponent, FieldStepListerComponent, MemberNamerComponent,
    OnlyMethodNamerComponent, OptionalConversionFinderComponent, PartialCounterpartFinderComponent,
    RequiredStateReaderComponent, SimilarVariantFinderComponent,
};
use cargo_cgp_dispatch::{
    AutoDispatchRecognizerComponent, BoundPartsReaderComponent, ProviderBoundReaderComponent,
    SearchDispatchedOwner, UseContextRecognizerComponent,
};
use cargo_cgp_facts::{
    BorrowShapeReaderComponent, DataDeriveNamerComponent, DataTraitRecognizerComponent,
    DeadEndLookupRecognizerComponent, DeriveCheckerComponent, FieldBoundReaderComponent,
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
    AdapterReaderComponent, BlanketDeadEndRecognizerComponent, CoreProviderReaderComponent,
    DispatchLookupRecognizerComponent, ImplMatcherComponent, JudgeEachArgument,
    KeyMatcherComponent, OtherArgumentsFinderComponent, ProvidedTraitFinderComponent,
    ProviderForImplFinderComponent, ProviderRequirementReaderComponent,
    ProviderSlotReaderComponent, RecognizeLookupWithoutShape, SlotCheckerComponent,
    TraitNamerComponent, UnmetLookupReaderComponent, WrittenDelegateReaderComponent,
};
use cargo_cgp_wiring::{
    NamespaceJoinReaderComponent, NamespaceLookupReaderComponent, PathRendererComponent,
    RegisteredPathFinderComponent, SegmentComparerComponent,
};
use cgp::prelude::*;

use crate::resolve::classify::{
    AskSolverForClone, AskWithProvider, CompareDeclaredNames, CompareKeyDefinitions,
    CompareVariantNames, CompareWithoutLifetimes, DecodeTag, FindToOptional, LookUpCounterpart,
    MatchOneArgument, NameTraitOfObligation, PrintFoldedBound, ReadAdaptingImpls, ReadBoundOfJoin,
    ReadBoundParts, ReadBuilderTarget, ReadConstraintOfImpl, ReadContextArgument, ReadCopyClause,
    ReadDataTraitBound, ReadDeclaredKind, ReadDelegateBound, ReadFieldDeclaration,
    ReadHasFieldBound, ReadIsProviderFor, ReadKnownObligation, ReadLookupOfBound, ReadOwnedGetter,
    ReadRequiredMapper, ReadShapeOfTy, ReadStructKind, ReadTuplePosition, ReadUnexpandedImpl,
    ReadUseDynObligation, RecognizeByDefinition, RecognizeByWalkImpl, RecognizeDeadEndByOwnImpl,
    RecognizeTableInParent, RecognizeUseContextByDefId, SearchAsDynImpl, SearchBuilderSteps,
    SearchDerefImpls, SearchEveryTrait, SearchNamedFields, SearchProviderForImpls,
    SearchRegistrations, SearchTraitItems, SpellPathCons,
};
use crate::resolve::ctx::RustcCx;
use crate::resolve::data::{LookUpDerive, ReadPresenceMarkers, RecognizeByFieldCrates};
use crate::resolve::label::RenderTyWithMacros;

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        BlanketDeadEndRecognizerComponent: RecognizeDeadEndByOwnImpl,
        DispatchLookupRecognizerComponent: RecognizeTableInParent,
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
        UnmetLookupReaderComponent: ReadDelegateBound,
        TraitNamerComponent: NameTraitOfObligation,
        DeadEndLookupRecognizerComponent: RecognizeLookupWithoutShape,
        PathRendererComponent: SpellPathCons,
        SegmentComparerComponent: CompareWithoutLifetimes,
        NamespaceJoinReaderComponent: ReadBoundOfJoin,
        RegisteredPathFinderComponent: SearchRegistrations,
        NamespaceLookupReaderComponent: ReadLookupOfBound,
        BoundPrinterComponent: PrintFoldedBound,
        DynProviderReaderComponent: ReadUseDynObligation,
        DynTraitRecognizerComponent: SearchAsDynImpl,
        DispatchedOwnerFinderComponent: SearchDispatchedOwner,
        BoundPartsReaderComponent: ReadBoundParts,
        AutoDispatchRecognizerComponent: RecognizeByWalkImpl,
        UseContextRecognizerComponent: RecognizeUseContextByDefId,
        ProviderBoundReaderComponent: ReadContextArgument,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        BlanketDeadEndRecognizerComponent,
        DispatchLookupRecognizerComponent,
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
        UnmetLookupReaderComponent,
        TraitNamerComponent,
        DeadEndLookupRecognizerComponent,
        PathRendererComponent,
        SegmentComparerComponent,
        NamespaceJoinReaderComponent,
        RegisteredPathFinderComponent,
        NamespaceLookupReaderComponent,
        BoundPrinterComponent,
        DynProviderReaderComponent,
        DynTraitRecognizerComponent,
        DispatchedOwnerFinderComponent,
        BoundPartsReaderComponent,
        AutoDispatchRecognizerComponent,
        UseContextRecognizerComponent,
        ProviderBoundReaderComponent,
    }
}
