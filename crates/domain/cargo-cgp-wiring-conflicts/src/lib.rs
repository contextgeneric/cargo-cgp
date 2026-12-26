#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod conflict_decision;
mod conflict_facts;
mod conflict_pair;
mod conflict_relation;
mod conflict_stage;
mod macro_call;
mod orphan;
mod orphan_candidate;
mod orphan_decision;
mod orphan_stage;
mod signals;
mod wiring_conflict;

pub use code::{
    DUPLICATE_REDIRECT, DUPLICATE_WIRING, MULTIPLE_NAMESPACES, ORPHAN_FOREIGN_NAMESPACE,
    OVERLAPPING_WIRING, REDIRECT_COLLISION,
};
pub use conflict_decision::{
    CanClassifyNamespaceConflict, CanClassifyTableConflict, CanConfirmTwinConflict,
    ClassifyWiringConflict, ConflictTrait, conflict_trait_of,
};
pub use conflict_facts::{
    CanCompareKeys, CanDescribeNamespace, CanRecognizeImplOverlap, CanRecognizeProviderMarker,
    ConflictSide, HasConflictSideType, ImplOverlapRecognizer, ImplOverlapRecognizerComponent,
    KeyComparer, KeyComparerComponent, NamespaceDescriber, NamespaceDescriberComponent,
    ProviderMarkerRecognizer, ProviderMarkerRecognizerComponent,
};
pub use conflict_pair::CanChooseConflictingPair;
pub use conflict_relation::{
    CanReadEntryTarget, CanRelateDirectEntries, CanRelateRedirects, EntryTarget,
};
pub use conflict_stage::WiringConflictStage;
pub use macro_call::{CanCompareMacroCalls, MacroCallComparer, MacroCallComparerComponent};
pub use orphan::{
    OrphanConflict, OrphanTrigger, PlanOrphanConflict, orphan_conflict_help, plan_orphan_conflict,
};
pub use orphan_candidate::{
    CanListOrphanCandidates, CanReadOrphanTrigger, CanRecognizeCgpMacroSpan,
    CgpMacroSpanRecognizer, CgpMacroSpanRecognizerComponent, HasOrphanCandidateType,
    OrphanCandidate, OrphanCandidateLister, OrphanCandidateListerComponent, OrphanTriggerReader,
    OrphanTriggerReaderComponent,
};
pub use orphan_decision::ClassifyOrphanConflict;
pub use orphan_stage::OrphanConflictStage;
pub use signals::mentions_orphan_param_text;
pub use wiring_conflict::{
    DuplicateRedirect, DuplicateWiring, MultipleNamespaces, OverlappingWiring,
    PlanDuplicateRedirect, PlanDuplicateWiring, PlanMultipleNamespaces, PlanOverlappingWiring,
    PlanRedirectCollision, RedirectCollision, WiringConflict, plan_duplicate_redirect,
    plan_duplicate_wiring, plan_multiple_namespaces, plan_overlapping_wiring,
    plan_redirect_collision, redirect_collision_help,
};
