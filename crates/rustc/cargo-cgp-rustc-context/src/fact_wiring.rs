//! The wiring, on the compiler's context, of the facts that the leaf classifier's decisions ask.
//! The context's own module wires those that other decisions ask too.

use cargo_cgp_bounds::{
    BoundPrinterComponent, DispatchedOwnerFinderComponent, DynProviderReaderComponent,
    DynTraitRecognizerComponent, UseTypeReaderComponent,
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
    FormatCheckerComponent, RaiserEntryReaderComponent, RaiserReaderComponent,
    TypeWithoutErrorFinderComponent, TypeWithoutKindFinderComponent,
};
use cargo_cgp_facts::{
    BorrowShapeReaderComponent, DataDeriveNamerComponent, DataTraitRecognizerComponent,
    DeriveCheckerComponent, FieldBoundReaderComponent, MemberNamerComponent,
    SimilarFieldFinderComponent, TyRendererComponent,
};
use cargo_cgp_fields::{
    CloneCheckerComponent, CopiedTypeReaderComponent, DeclaredFieldFinderComponent,
    DerefTargetReaderComponent, FieldOwnerFinderComponent, FieldTypeReaderComponent,
    NamedFieldsRecognizerComponent, OwnedReadReaderComponent, RequiredAssocTypeReaderComponent,
    RequiredFieldTypeReaderComponent, TupleIndexNamerComponent,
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
use cargo_cgp_rustc_bounds::{
    PrintFoldedBound, ReadUseDynObligation, ReadUseTypeObligation, SearchAsDynImpl,
};
use cargo_cgp_rustc_data::{DataReaders, DecodeTag, ReadDeclaredKind};
use cargo_cgp_rustc_data_traits::{LookUpDerive, RecognizeByFieldCrates};
use cargo_cgp_rustc_dispatch::DispatchReaders;
use cargo_cgp_rustc_errors::ErrorReaders;
use cargo_cgp_rustc_fields::{CompareDeclaredNames, FieldReaders, ReadHasFieldBound};
use cargo_cgp_rustc_misdirected_impls::FindMisdirectedImpl;
use cargo_cgp_rustc_partial::ReadPresenceMarkers;
use cargo_cgp_rustc_providers::{
    AskWithProvider, CompareKeyDefinitions, MatchOneArgument, ReadAdaptingImpls, ReadDelegateBound,
    ReadIsProviderFor, ReadKnownObligation, ReadUnexpandedImpl, RecognizeByDefinition,
    SearchEveryTrait, SearchProviderForImpls,
};
use cargo_cgp_rustc_render::RenderTyWithMacros;
use cargo_cgp_rustc_wiring::WiringReaders;
use cargo_cgp_wiring::{
    NamespaceLookupReaderComponent, PathRendererComponent, RegisteredPathFinderComponent,
    ShortNamePlacerComponent,
};
use cgp::prelude::*;

use crate::RustcCx;

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        @cargo_cgp.data: DataReaders,
        @cargo_cgp.fields: FieldReaders,
        @cargo_cgp.wiring: WiringReaders,
        @cargo_cgp.errors: ErrorReaders,
        @cargo_cgp.dispatch: DispatchReaders,
        DataTraitRecognizerComponent: RecognizeByFieldCrates,
        DataDeriveNamerComponent: LookUpDerive,
        DeriveCheckerComponent: ReadDeclaredKind,
        MemberNamerComponent: DecodeTag,
        BorrowShapeReaderComponent: ReadShapeOfTy,
        FieldBoundReaderComponent: ReadHasFieldBound,
        SimilarFieldFinderComponent: CompareDeclaredNames,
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
        BoundPrinterComponent: PrintFoldedBound,
        DynProviderReaderComponent: ReadUseDynObligation,
        DynTraitRecognizerComponent: SearchAsDynImpl,
        UseTypeReaderComponent: ReadUseTypeObligation,
        DispatchedOwnerFinderComponent: SearchDispatchedOwner,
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
        RequiredAssocTypeReaderComponent,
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
        RegisteredPathFinderComponent,
        NamespaceLookupReaderComponent,
        ShortNamePlacerComponent,
        BoundPrinterComponent,
        DynProviderReaderComponent,
        DynTraitRecognizerComponent,
        UseTypeReaderComponent,
        DispatchedOwnerFinderComponent,
        AutoDispatchRecognizerComponent,
        UseContextRecognizerComponent,
        PayloadImplFinderComponent,
        VariantCheckerComponent,
        LocalPayloadRecognizerComponent,
        FirstPayloadReaderComponent,
        TypeWithoutKindFinderComponent,
        TypeWithoutErrorFinderComponent,
        RaiserReaderComponent,
        FormatCheckerComponent,
        RaiserEntryReaderComponent,
    }
}
