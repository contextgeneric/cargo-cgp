#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

pub mod code;
pub mod diagnosis;
pub mod signals;

pub use diagnosis::{
    AutoDispatchOverlap, BodyMistakeFacts, BodyMistakeKind, BodySignal, BoundLeafFacts,
    BoundLeafShape, BuilderStepFailure, CanWordFailureClass, CauseHeadline, CauseNotes,
    CauseSignature, CoalescedHeadline, CompositeStepOutOfOrder, ConsumerFailure, ConsumerHeader,
    DataOperationFailure, DiagnosisPlan, FailedSubject, FailureClassWorder,
    FailureClassWorderComponent, GetterReturnsNonCopy, GroupBySharedCause, Leaf, LogFieldForm,
    LogFieldNotLogValue, MergedCause, MissingUseProvider, OverlapTarget, OwnedGetter, PendingNote,
    PlanAutoDispatchOverlap, PlanCompositeStepOutOfOrder, PlanGetterReturnsNonCopy,
    PlanLogFieldNotLogValue, PlanMissingUseProvider, PlanQuestionMarkOnForeignError, PlanResolved,
    PlanUndeclaredRequirement, PlanUndeclaredTrait, PlanUnimportedAbstractType, PlanUntypedRaise,
    PlanWrapForeignError, ProviderFailure, QuestionMarkOnForeignError, RealLeaf, RenderNote,
    Requirement, Resolved, ResolvedClass, SharedWordings, UndeclaredRequirement, UndeclaredTrait,
    UnimportedAbstractType, UntypedRaise, UseTypeMisspelling, WordBuilderStepFailure,
    WordConsumerFailure, WordDataOperationFailure, WordProviderFailure, WordWrapperFailure,
    WrapForeignError, WrapperFailure, body_mistake, bound_leaf_shape, coalesce_underived_fields,
    composite_step_out_of_order_help, follows_rejected_derive, getter_returns_non_copy_helps,
    log_field_not_log_value_help, missing_use_provider_help, plan_auto_dispatch_overlap,
    plan_composite_step_out_of_order, plan_getter_returns_non_copy, plan_log_field_not_log_value,
    plan_missing_use_provider, plan_question_mark_on_foreign_error, plan_undeclared_requirement,
    plan_undeclared_trait, plan_unimported_abstract_type, plan_untyped_raise,
    plan_wrap_foreign_error, question_mark_on_foreign_error_help, undeclared_requirement_helps,
    undeclared_trait_help, unimported_abstract_type_help, untyped_raise_help,
    use_type_misspelling_help, wrap_foreign_error_help,
};
pub use signals::{
    is_copy_bound_text, is_log_value_bound_text, is_question_mark_conversion_text,
    is_untyped_raise_bound_text, unresolved_assoc_type,
};
