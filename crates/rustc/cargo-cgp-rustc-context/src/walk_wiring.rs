//! The wiring, on the compiler's context, of the facts that the walk alone asks.

use cargo_cgp_rustc_labels::{LabelByTrait, RenderTraitGenerics};
use cargo_cgp_rustc_misdirected_impls::ReadMisdirectedClauses;
use cargo_cgp_rustc_solver::{AskSolverForOverflow, CheckProjectionsOfImpl, ReadImplSubject};
use cargo_cgp_rustc_walk::{
    CompareParts, CountParts, EraseRegions, FindErrorType, FindPlaceholder, HashNode,
    HashObligation, NodeKey, ReadAdtHead, ReadFieldSupertrait, ReadHolderKind,
    RecognizeCheckTraits, RecognizeDelegateComponent, RecognizeHasField, TrimUnknownTail,
};
use cargo_cgp_rustc_wired_types::RecognizeContextAdt;
use cargo_cgp_walk::{
    ContextRecognizerComponent, DepthCapGetterComponent, FieldAccessRecognizerComponent,
    FieldHolderRecognizerComponent, FieldReadFinderComponent, FingerprintTypeProviderComponent,
    ImplSubjectRecognizerComponent, KeepInCache, LifetimeEraserComponent,
    MisdirectedImplReaderComponent, NodeKeeperComponent, NodeKeyBuilderComponent,
    NodeKeyTypeProviderComponent, ObligationComparerComponent, ObligationFingerprinterComponent,
    ObligationLabelerComponent, ObligationMeasurerComponent, OpenLookupTrimmerComponent,
    OpenTypeRecognizerComponent, OverflowCheckerComponent, ProjectionMismatchFinderComponent,
    ProviderCheckRecognizerComponent, TableLookupRecognizerComponent, TraitRendererComponent,
    TypeErrorRecognizerComponent, TypeHeadReaderComponent, UseMaxDepth,
};
use cgp::prelude::*;
use rustc_data_structures::fingerprint::Fingerprint;

use crate::RustcCx;

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        TableLookupRecognizerComponent: RecognizeDelegateComponent,
        ProviderCheckRecognizerComponent: RecognizeCheckTraits,
        FieldAccessRecognizerComponent: RecognizeHasField,
        FieldReadFinderComponent: ReadFieldSupertrait,
        FieldHolderRecognizerComponent: ReadHolderKind,
        ImplSubjectRecognizerComponent: ReadImplSubject,
        FingerprintTypeProviderComponent: UseType<Fingerprint>,
        NodeKeyTypeProviderComponent: UseType<NodeKey>,
        LifetimeEraserComponent: EraseRegions,
        ObligationFingerprinterComponent: HashObligation,
        NodeKeyBuilderComponent: HashNode,
        OpenTypeRecognizerComponent: FindPlaceholder,
        TypeErrorRecognizerComponent: FindErrorType,
        ContextRecognizerComponent: RecognizeContextAdt,
        ObligationLabelerComponent: LabelByTrait,
        OpenLookupTrimmerComponent: TrimUnknownTail,
        ProjectionMismatchFinderComponent: CheckProjectionsOfImpl,
        MisdirectedImplReaderComponent: ReadMisdirectedClauses,
        TraitRendererComponent: RenderTraitGenerics,
        NodeKeeperComponent: KeepInCache,
        DepthCapGetterComponent: UseMaxDepth,
        TypeHeadReaderComponent: ReadAdtHead,
        ObligationMeasurerComponent: CountParts,
        ObligationComparerComponent: CompareParts,
        OverflowCheckerComponent: AskSolverForOverflow,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        TableLookupRecognizerComponent,
        ProviderCheckRecognizerComponent,
        FieldAccessRecognizerComponent,
        FieldReadFinderComponent,
        FieldHolderRecognizerComponent,
        ImplSubjectRecognizerComponent,
        FingerprintTypeProviderComponent,
        NodeKeyTypeProviderComponent,
        LifetimeEraserComponent,
        ObligationFingerprinterComponent,
        NodeKeyBuilderComponent,
        OpenTypeRecognizerComponent,
        TypeErrorRecognizerComponent,
        ContextRecognizerComponent,
        ObligationLabelerComponent,
        OpenLookupTrimmerComponent,
        ProjectionMismatchFinderComponent,
        MisdirectedImplReaderComponent,
        TraitRendererComponent,
        NodeKeeperComponent,
        DepthCapGetterComponent,
        TypeHeadReaderComponent,
        ObligationMeasurerComponent,
        ObligationComparerComponent,
        OverflowCheckerComponent,
    }
}
