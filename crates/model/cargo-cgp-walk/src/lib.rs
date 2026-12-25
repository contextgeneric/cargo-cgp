#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod context;
mod identity;
mod label;
mod machinery;
mod misdirected_impl;
mod open_lookup;
mod projection_mismatch;
mod rendered_trait;
mod unsettled;

pub use context::{CanRecognizeContext, ContextRecognizer, ContextRecognizerComponent};
pub use identity::{
    CanBuildNodeKey, CanEraseLifetimes, CanFingerprint, FingerprintTypeProvider,
    FingerprintTypeProviderComponent, HasFingerprintType, HasNodeKeyType, LifetimeEraser,
    LifetimeEraserComponent, NodeKeyBuilder, NodeKeyBuilderComponent, NodeKeyTypeProvider,
    NodeKeyTypeProviderComponent, ObligationFingerprinter, ObligationFingerprinterComponent,
};
pub use label::{CanLabelObligation, ObligationLabeler, ObligationLabelerComponent};
pub use machinery::{
    CanRecognizeFieldAccess, CanRecognizeProviderCheck, CanRecognizeRedirectLookup,
    CanRecognizeTableLookup, FieldAccessRecognizer, FieldAccessRecognizerComponent,
    ProviderCheckRecognizer, ProviderCheckRecognizerComponent, RedirectLookupRecognizer,
    RedirectLookupRecognizerComponent, TableLookupRecognizer, TableLookupRecognizerComponent,
};
pub use misdirected_impl::{
    CanReadMisdirectedImpl, MisdirectedImplReader, MisdirectedImplReaderComponent,
};
pub use open_lookup::{CanTrimOpenLookup, OpenLookupTrimmer, OpenLookupTrimmerComponent};
pub use projection_mismatch::{
    CanFindProjectionMismatch, ProjectionMismatchFinder, ProjectionMismatchFinderComponent,
};
pub use rendered_trait::{CanRenderTrait, TraitRenderer, TraitRendererComponent};
pub use unsettled::{
    CanRecognizeOpenType, CanRecognizeTypeError, OpenTypeRecognizer, OpenTypeRecognizerComponent,
    TypeErrorRecognizer, TypeErrorRecognizerComponent,
};
