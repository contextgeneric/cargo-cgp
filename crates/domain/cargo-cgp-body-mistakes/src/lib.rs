#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod body_mistake;
mod body_mistake_stages;
mod body_site;
mod code;
mod error_call_decision;
mod error_facts;
mod log_facts;
mod log_field_decision;
mod question_mark_decision;
mod signals;
mod source_error;
mod written_alias;

pub use body_mistake::{
    LogFieldForm, LogFieldNotLogValue, PlanLogFieldNotLogValue, PlanQuestionMarkOnForeignError,
    PlanUntypedRaise, PlanWrapForeignError, QuestionMarkOnForeignError, RaisedBy, SourceError,
    UntypedRaise, WrapForeignError, log_field_not_log_value_help, plan_log_field_not_log_value,
    plan_question_mark_on_foreign_error, plan_untyped_raise, plan_wrap_foreign_error,
    question_mark_on_foreign_error_help, raise_bound_text, untyped_raise_help,
    wrap_foreign_error_help,
};
pub use body_mistake_stages::{
    LogFieldNotLogValueStage, QuestionMarkOnForeignErrorStage, UntypedRaiseStage,
    WrapForeignErrorStage,
};
pub use body_site::{BodySite, HasBodySiteType};
pub use code::{
    LOG_FIELD_NOT_LOG_VALUE, QUESTION_MARK_ON_FOREIGN_ERROR, UNTYPED_RAISE_ERROR,
    WRAP_ERROR_ON_FOREIGN_ERROR,
};
pub use error_call_decision::{ClassifyUntypedRaise, ClassifyWrapForeignError, HostErrorCallAt};
pub use error_facts::{
    CanListErrorCalls, CanListQuestionMarks, CanListRaisedSources, CanNameLifetimes,
    CanReadMatchedError, CanReadReturnedError, CanRecognizeErrorTrait, ErrorCall, ErrorCallKind,
    ErrorCallLister, ErrorCallListerComponent, ErrorTraitRecognizer, ErrorTraitRecognizerComponent,
    HasErrorBodyTypes, LifetimeNamer, LifetimeNamerComponent, MatchedErrorReader,
    MatchedErrorReaderComponent, QuestionMark, QuestionMarkLister, QuestionMarkListerComponent,
    RaisedSourceLister, RaisedSourceListerComponent, ReturnedErrorReader,
    ReturnedErrorReaderComponent,
};
pub use log_facts::{
    CanCheckFormatting, CanCheckLogValue, CanListLogFields, CanListLogKeys, FormattingChecker,
    FormattingCheckerComponent, HasLogFieldType, LogField, LogFieldLister, LogFieldListerComponent,
    LogKeyLister, LogKeyListerComponent, LogValueChecker, LogValueCheckerComponent,
};
pub use log_field_decision::{ClassifyLogFieldNotLogValue, LogFieldTypeForm};
pub use question_mark_decision::{ClassifyQuestionMarkOnForeignError, IsContextError};
pub use signals::{
    is_log_value_bound_text, is_question_mark_conversion_text, is_untyped_raise_bound_text,
};
pub use source_error::{DescribeSource, DescribeUndeclaredSource};
pub use written_alias::{
    CanReadWrittenAlias, HasWrittenAliasType, WrittenAlias, WrittenAliasReader,
    WrittenAliasReaderComponent,
};
