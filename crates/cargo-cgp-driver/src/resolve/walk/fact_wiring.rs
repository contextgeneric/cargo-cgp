//! The wiring, on the compiler's context, of the facts that the walk alone asks.

use cargo_cgp_walk::{
    ContextRecognizerComponent, FieldAccessRecognizerComponent, FingerprintTypeProviderComponent,
    LifetimeEraserComponent, MisdirectedImplReaderComponent, NodeKeyBuilderComponent,
    NodeKeyTypeProviderComponent, ObligationFingerprinterComponent, ObligationLabelerComponent,
    OpenLookupTrimmerComponent, OpenTypeRecognizerComponent, ProjectionMismatchFinderComponent,
    ProviderCheckRecognizerComponent, RedirectLookupRecognizerComponent,
    TableLookupRecognizerComponent, TraitRendererComponent, TypeErrorRecognizerComponent,
};
use cgp::prelude::*;
use rustc_data_structures::fingerprint::Fingerprint;

use crate::resolve::cache::NodeKey;
use crate::resolve::ctx::RustcCx;
use crate::resolve::label::{LabelByTrait, RenderTraitGenerics};
use crate::resolve::query::{CheckProjectionsOfImpl, ReadMisdirectedClauses, RecognizeContextAdt};
use crate::resolve::walk::{
    EraseRegions, FindErrorType, FindPlaceholder, HashNode, HashObligation, RecognizeCheckTraits,
    RecognizeDelegateComponent, RecognizeHasField, RecognizeRedirectLookup, TrimUnknownTail,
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
        RedirectLookupRecognizerComponent: RecognizeRedirectLookup,
        TraitRendererComponent: RenderTraitGenerics,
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
        RedirectLookupRecognizerComponent,
        TraitRendererComponent,
    }
}
