#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod children;
mod context;
mod depth_cap;
mod dispatch_step;
mod identity;
mod label;
mod machinery;
mod misdirected_impl;
mod missing_wiring;
mod node;
mod node_cache;
mod open_lookup;
mod overflow_step;
mod projection_mismatch;
mod rendered_trait;
mod repeating_tail;
mod results;
mod sub_result;
mod unsettled;
mod vocabulary;

pub use children::{CanSelectChildren, HasNodeStepType, NodeStep};
pub use context::{CanRecognizeContext, ContextRecognizer, ContextRecognizerComponent};
pub use depth_cap::{DepthCapGetter, DepthCapGetterComponent, HasDepthCap, MAX_DEPTH, UseMaxDepth};
pub use dispatch_step::CanNameDispatchStep;
pub use identity::{
    CanBuildNodeKey, CanEraseLifetimes, CanFingerprint, FingerprintTypeProvider,
    FingerprintTypeProviderComponent, HasFingerprintType, HasNodeKeyType, LifetimeEraser,
    LifetimeEraserComponent, NodeKeyBuilder, NodeKeyBuilderComponent, NodeKeyTypeProvider,
    NodeKeyTypeProviderComponent, ObligationFingerprinter, ObligationFingerprinterComponent,
};
pub use label::{CanLabelObligation, ObligationLabeler, ObligationLabelerComponent};
pub use machinery::{
    CanRecognizeFieldAccess, CanRecognizeProviderCheck, CanRecognizeTableLookup,
    FieldAccessRecognizer, FieldAccessRecognizerComponent, ProviderCheckRecognizer,
    ProviderCheckRecognizerComponent, TableLookupRecognizer, TableLookupRecognizerComponent,
};
pub use misdirected_impl::{
    CanReadMisdirectedImpl, MisdirectedImplReader, MisdirectedImplReaderComponent,
};
pub use missing_wiring::CanFindMissingWiring;
pub use node::CanWalk;
pub use node_cache::{
    CanKeepNode, HasResolveCache, KeepInCache, NodeKeeper, NodeKeeperComponent, ResolveCache,
};
pub use open_lookup::{CanTrimOpenLookup, OpenLookupTrimmer, OpenLookupTrimmerComponent};
pub use overflow_step::CanNameCut;
pub use projection_mismatch::{
    CanFindProjectionMismatch, ProjectionMismatchFinder, ProjectionMismatchFinderComponent,
};
pub use rendered_trait::{CanRenderTrait, TraitRenderer, TraitRendererComponent};
pub use repeating_tail::repeating_tail;
pub use results::CanEndPath;
pub use sub_result::{HasSubResultType, SubCause, SubResult};
pub use unsettled::{
    CanRecognizeOpenType, CanRecognizeTypeError, OpenTypeRecognizer, OpenTypeRecognizerComponent,
    TypeErrorRecognizer, TypeErrorRecognizerComponent,
};
pub use vocabulary::CanJudgeObligation;
