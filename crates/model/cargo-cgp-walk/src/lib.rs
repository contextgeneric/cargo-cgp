#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod children;
mod context;
mod depth_cap;
mod dispatch_step;
mod field_holder;
mod first_round;
mod growth;
mod identity;
mod impl_subject;
mod known_loops;
mod label;
mod machinery;
mod measure;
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
mod type_head;
mod unsettled;
mod vocabulary;
mod walk_end;

pub use children::{CanSelectChildren, HasNodeStepType, NodeStep};
pub use context::{CanRecognizeContext, ContextRecognizer, ContextRecognizerComponent};
pub use depth_cap::{DepthCapGetter, DepthCapGetterComponent, HasDepthCap, MAX_DEPTH, UseMaxDepth};
pub use dispatch_step::CanNameDispatchStep;
pub use field_holder::{
    CanRecognizeFieldHolder, FieldHolderRecognizer, FieldHolderRecognizerComponent,
};
pub use first_round::first_round_causes;
pub use growth::{CanFollowGrowth, GROWING_ROUNDS, GROWTH_WINDOW, MAX_GROWTH, MAX_SIZE};
pub use identity::{
    CanBuildNodeKey, CanEraseLifetimes, CanFingerprint, FingerprintTypeProvider,
    FingerprintTypeProviderComponent, HasFingerprintType, HasNodeKeyType, LifetimeEraser,
    LifetimeEraserComponent, NodeKeyBuilder, NodeKeyBuilderComponent, NodeKeyTypeProvider,
    NodeKeyTypeProviderComponent, ObligationFingerprinter, ObligationFingerprinterComponent,
};
pub use impl_subject::{
    CanRecognizeImplSubject, ImplSubjectRecognizer, ImplSubjectRecognizerComponent,
};
pub use known_loops::{
    IRREGULAR_REPEATS, KnownLoop, KnownLoops, LoopEnd, Stage, WHOLE_ROUNDS, loop_at_end,
    rounds_before_end,
};
pub use label::{CanLabelObligation, ObligationLabeler, ObligationLabelerComponent};
pub use machinery::{
    CanFindFieldRead, CanRecognizeFieldAccess, CanRecognizeProviderCheck, CanRecognizeTableLookup,
    FieldAccessRecognizer, FieldAccessRecognizerComponent, FieldReadFinder,
    FieldReadFinderComponent, ProviderCheckRecognizer, ProviderCheckRecognizerComponent,
    TableLookupRecognizer, TableLookupRecognizerComponent,
};
pub use measure::{
    CanCheckOverflow, CanCompareObligations, CanMeasureObligation, ObligationComparer,
    ObligationComparerComponent, ObligationMeasurer, ObligationMeasurerComponent, OverflowChecker,
    OverflowCheckerComponent,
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
pub use type_head::{CanReadTypeHead, TypeHeadReader, TypeHeadReaderComponent};
pub use unsettled::{
    CanRecognizeOpenType, CanRecognizeTypeError, OpenTypeRecognizer, OpenTypeRecognizerComponent,
    TypeErrorRecognizer, TypeErrorRecognizerComponent,
};
pub use vocabulary::CanJudgeObligation;
pub use walk_end::WalkEnd;
