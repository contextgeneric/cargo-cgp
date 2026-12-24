#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

pub mod code;
pub mod diagnosis;
pub mod signals;

pub use diagnosis::{
    AutoDispatchOverlap, BodyMistakeFacts, BodyMistakeKind, BodySignal, BoundLeafFacts,
    BoundLeafShape, BuilderStepFailure, CanWordFailureClass, CauseHeadline, CauseNotes,
    CauseSignature, CoalescedHeadline, ConsumerFailure, ConsumerHeader, DataOperationFailure,
    DiagnosisPlan, FailedSubject, FailureClassWorder, FailureClassWorderComponent,
    GroupBySharedCause, Leaf, LogFieldForm, LogFieldNotLogValue, MergedCause, OverlapTarget,
    PendingNote, PlanAutoDispatchOverlap, PlanLogFieldNotLogValue, PlanQuestionMarkOnForeignError,
    PlanResolved, PlanUntypedRaise, PlanWrapForeignError, ProviderFailure,
    QuestionMarkOnForeignError, RealLeaf, RenderNote, Resolved, ResolvedClass, SharedWordings,
    UntypedRaise, WordBuilderStepFailure, WordConsumerFailure, WordDataOperationFailure,
    WordProviderFailure, WordWrapperFailure, WrapForeignError, WrapperFailure, body_mistake,
    bound_leaf_shape, coalesce_underived_fields, follows_rejected_derive,
    log_field_not_log_value_help, plan_auto_dispatch_overlap, plan_log_field_not_log_value,
    plan_question_mark_on_foreign_error, plan_untyped_raise, plan_wrap_foreign_error,
    question_mark_on_foreign_error_help, untyped_raise_help, wrap_foreign_error_help,
};
pub use signals::{
    is_log_value_bound_text, is_question_mark_conversion_text, is_untyped_raise_bound_text,
};
