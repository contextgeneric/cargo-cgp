#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

pub mod code;
pub mod diagnosis;

pub use diagnosis::{
    CanWordFailureClass, CauseHeadline, CauseNotes, CauseSignature, CoalescedHeadline,
    ConsumerHeader, DiagnosisPlan, FailedSubject, FailureClassWorder, FailureClassWorderComponent,
    GroupBySharedCause, MergedCause, PendingNote, PlanResolved, RenderNote, SharedWordings,
    WordBuilderStepFailure, WordConsumerFailure, WordDataOperationFailure, WordProviderFailure,
    WordWrapperFailure,
};
