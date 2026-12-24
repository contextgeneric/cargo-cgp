#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod body_mistake;
mod code;
mod signals;

pub use body_mistake::{
    BodyMistakeFacts, BodyMistakeKind, BodySignal, LogFieldForm, LogFieldNotLogValue,
    PlanLogFieldNotLogValue, PlanQuestionMarkOnForeignError, PlanUntypedRaise,
    PlanWrapForeignError, QuestionMarkOnForeignError, UntypedRaise, WrapForeignError, body_mistake,
    log_field_not_log_value_help, plan_log_field_not_log_value,
    plan_question_mark_on_foreign_error, plan_untyped_raise, plan_wrap_foreign_error,
    question_mark_on_foreign_error_help, untyped_raise_help, wrap_foreign_error_help,
};
pub use code::{
    LOG_FIELD_NOT_LOG_VALUE, QUESTION_MARK_ON_FOREIGN_ERROR, UNTYPED_RAISE_ERROR,
    WRAP_ERROR_ON_FOREIGN_ERROR,
};
pub use signals::{
    is_log_value_bound_text, is_question_mark_conversion_text, is_untyped_raise_bound_text,
};
