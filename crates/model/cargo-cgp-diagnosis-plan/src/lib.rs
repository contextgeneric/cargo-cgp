#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod categorized_header;
mod code;
mod diagnosis_plan;
mod failure_class;
mod group;
mod headline;
mod mismatch_leaf;
mod note;
mod pending_note;
mod signature;

pub use code::{
    ABSTRACT_TYPE_BOUND, ABSTRACT_TYPE_MISMATCH, BUILDER_STEP_UNIMPLEMENTED,
    CONSUMER_TRAIT_UNIMPLEMENTED, DATA_OPERATION_UNIMPLEMENTED, FIELD_TYPE_MISMATCH,
    WRAPPER_TRAIT_UNIMPLEMENTED,
};
pub use diagnosis_plan::{DiagnosisPlan, PlanResolved};
pub use failure_class::{
    CanWordFailureClass, ConsumerHeader, FailedSubject, FailureClassWorder,
    FailureClassWorderComponent, WordBuilderStepFailure, WordConsumerFailure,
    WordDataOperationFailure, WordProviderFailure, WordWrapperFailure,
};
pub use group::GroupBySharedCause;
pub use headline::{CauseHeadline, CoalescedHeadline, MergedCause};
pub use mismatch_leaf::{assoc_mismatch_leaf, mismatch_leaf};
pub use note::CauseNotes;
pub use pending_note::{PendingNote, RenderNote};
pub use signature::CauseSignature;
