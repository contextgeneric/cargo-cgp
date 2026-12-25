//! The wiring, on the compiler's context, of the facts that the walk alone asks.

use cargo_cgp_rustc_labels::{LabelByTrait, RenderTraitGenerics};
use cargo_cgp_rustc_misdirected_impls::ReadMisdirectedClauses;
use cargo_cgp_rustc_solver::CheckProjectionsOfImpl;
use cargo_cgp_rustc_wired_types::RecognizeContextAdt;
use cargo_cgp_walk::{
    ContextRecognizerComponent, DepthCapGetterComponent, FieldAccessRecognizerComponent,
    FingerprintTypeProviderComponent, KeepInCache, LifetimeEraserComponent,
    MisdirectedImplReaderComponent, NodeKeeperComponent, NodeKeyBuilderComponent,
    NodeKeyTypeProviderComponent, ObligationFingerprinterComponent, ObligationLabelerComponent,
    OpenLookupTrimmerComponent, OpenTypeRecognizerComponent, ProjectionMismatchFinderComponent,
    ProviderCheckRecognizerComponent, TableLookupRecognizerComponent, TraitRendererComponent,
    TypeErrorRecognizerComponent, UseMaxDepth,
};
use cgp::prelude::*;
use rustc_data_structures::fingerprint::Fingerprint;

use crate::resolve::ctx::RustcCx;
use crate::resolve::node_key::NodeKey;
use crate::resolve::walk::{
    EraseRegions, FindErrorType, FindPlaceholder, HashNode, HashObligation, RecognizeCheckTraits,
    RecognizeDelegateComponent, RecognizeHasField, TrimUnknownTail,
};

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        TableLookupRecognizerComponent: RecognizeDelegateComponent,
        ProviderCheckRecognizerComponent: RecognizeCheckTraits,
        FieldAccessRecognizerComponent: RecognizeHasField,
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
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        TableLookupRecognizerComponent,
        ProviderCheckRecognizerComponent,
        FieldAccessRecognizerComponent,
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
    }
}
