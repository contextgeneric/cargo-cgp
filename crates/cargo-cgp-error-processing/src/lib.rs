#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

pub mod code;
pub mod diagnosis;

pub use diagnosis::{
    BoundLeafFacts, BoundLeafShape, BuilderStepFailure, CanWordFailureClass, CauseHeadline,
    CauseNotes, CauseSignature, CoalescedHeadline, ConsumerFailure, ConsumerHeader,
    DataOperationFailure, DiagnosisPlan, FailedSubject, FailureClassWorder,
    FailureClassWorderComponent, GroupBySharedCause, Leaf, MergedCause, PendingNote, PlanResolved,
    ProviderFailure, RealLeaf, RenderNote, Resolved, ResolvedClass, SharedWordings,
    WordBuilderStepFailure, WordConsumerFailure, WordDataOperationFailure, WordProviderFailure,
    WordWrapperFailure, WrapperFailure, bound_leaf_shape, coalesce_underived_fields,
    follows_rejected_derive,
};
