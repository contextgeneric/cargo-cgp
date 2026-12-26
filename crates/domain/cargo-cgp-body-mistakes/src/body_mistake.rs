//! The rustc-free model and wording for a mistake in a body that `#[handle_error]` or
//! `#[handle_log]` rewrites (`[CGP-E080]` to `[CGP-E083]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/body-mistakes.md`.

use cargo_cgp_plan::{ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy};
use cgp::prelude::*;

use crate::code::{
    LOG_FIELD_NOT_LOG_VALUE, QUESTION_MARK_ON_FOREIGN_ERROR, UNTYPED_RAISE_ERROR,
    WRAP_ERROR_ON_FOREIGN_ERROR,
};

/// `[CGP-E080]`: `?` on a `Result` whose error is the foreign `source`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionMarkOnForeignError {
    /// The error type the `?` cannot convert, e.g. `ParseIntError`.
    pub source: String,
    /// Whether the impl declares a raise bound for `source`, so an untyped `.raise_error()`
    /// resolves.
    pub declared: bool,
}

/// `[CGP-E081]`: an untyped `.raise_error()` or `.raise_and_wrap_error()` whose source type nothing
/// declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UntypedRaise {
    /// The function or method whose body holds the call, e.g. `parse_level`, or the constant whose
    /// value does.
    pub function: String,
    /// The receiver's error type, when the tool reads it.
    pub source: Option<String>,
    /// Whether the call also wraps the error, as `.raise_and_wrap_error()` does.
    pub wraps: bool,
}

/// `[CGP-E082]`: `.wrap_error()` on a `Result` whose error is the foreign `source`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrapForeignError {
    /// The error type the `Result` holds, e.g. `ParseIntError`.
    pub source: String,
}

/// `[CGP-E083]`: a log field whose type is not a `LogValue`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogFieldNotLogValue {
    /// The field's key, e.g. `user`.
    pub field: String,
    /// The field's type as the body writes it, e.g. `User`.
    pub ty: String,
    /// The form of the type, which decides the fix.
    pub form: LogFieldForm,
}

/// The form of a log field's type, which decides the fix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogFieldForm {
    /// A concrete type, with the formatting traits the solver confirms for it.
    Concrete {
        /// Whether the type implements `Debug`.
        debug: bool,
        /// Whether the type implements `Display`.
        display: bool,
    },
    /// An abstract type that the function imports from `trait_name`.
    Abstract {
        /// The function whose body logs the field.
        function: String,
        /// The trait that declares the type, e.g. `HasUserType`.
        trait_name: String,
    },
    /// A generic parameter of the function.
    Generic {
        /// The function whose body logs the field.
        function: String,
    },
}

/// The coded header that replaces rustc's message for a `?` on a foreign error.
pub fn plan_question_mark_on_foreign_error(mistake: &QuestionMarkOnForeignError) -> String {
    format!(
        "[{QUESTION_MARK_ON_FOREIGN_ERROR}] `?` cannot convert a `{}` into the context's abstract \
         `Error`",
        mistake.source
    )
}

/// The `help` that names the fix for a `?` on a foreign error. It names the attribute whose magic
/// method it uses, so it holds whether or not the body already carries the attribute, as each of a
/// body mistake's helps does.
pub fn question_mark_on_foreign_error_help(mistake: &QuestionMarkOnForeignError) -> String {
    let QuestionMarkOnForeignError { source, declared } = mistake;
    // An untyped `.raise_error()` would fail next without a declared source.
    let call = if *declared {
        ".raise_error()?".to_owned()
    } else {
        format!(".raise_error::<{source}>()?")
    };
    format!("raise it with `{call}`, a magic method of `#[handle_error]`")
}

/// The coded header that replaces rustc's message for an untyped `.raise_error()`.
pub fn plan_untyped_raise(mistake: &UntypedRaise) -> String {
    let method = if mistake.wraps {
        "raise_and_wrap_error"
    } else {
        "raise_error"
    };
    format!(
        "[{UNTYPED_RAISE_ERROR}] `.{method}()` raises a source error type that `{}` does not declare",
        mistake.function
    )
}

/// The `help` that names the fixes for an untyped `.raise_error()`.
pub fn untyped_raise_help(mistake: &UntypedRaise) -> String {
    let source = mistake.source.as_deref().unwrap_or("E");
    let call = if mistake.wraps {
        format!(".raise_and_wrap_error::<{source}>(…)")
    } else {
        format!(".raise_error::<{source}>()")
    };
    format!(
        "list the type in the attribute, as `#[handle_error({source})]`, or name it at the call, \
         as `{call}`"
    )
}

/// The coded header that replaces rustc's message for `.wrap_error()` on a foreign error.
pub fn plan_wrap_foreign_error(mistake: &WrapForeignError) -> String {
    format!(
        "[{WRAP_ERROR_ON_FOREIGN_ERROR}] `.wrap_error()` wraps the context's abstract `Error`, but \
         this `Result` holds a `{}`",
        mistake.source
    )
}

/// The `help` that names the fix for `.wrap_error()` on a foreign error.
pub fn wrap_foreign_error_help(mistake: &WrapForeignError) -> String {
    format!(
        "raise and wrap it in one call: replace `.wrap_error(…)` with \
         `.raise_and_wrap_error::<{}>(…)`",
        mistake.source
    )
}

/// The coded header that replaces rustc's message for a log field that is not a `LogValue`.
pub fn plan_log_field_not_log_value(mistake: &LogFieldNotLogValue) -> String {
    let LogFieldNotLogValue { field, ty, form } = mistake;
    match form {
        LogFieldForm::Concrete { .. } => format!(
            "[{LOG_FIELD_NOT_LOG_VALUE}] the log field `{field}` has the type `{ty}`, which is \
             not a `LogValue`"
        ),
        LogFieldForm::Abstract { function, .. } => format!(
            "[{LOG_FIELD_NOT_LOG_VALUE}] the log field `{field}` has the abstract type `{ty}`, \
             which `{function}` does not bound by `LogValue`"
        ),
        LogFieldForm::Generic { function } => format!(
            "[{LOG_FIELD_NOT_LOG_VALUE}] the log field `{field}` has the generic type `{ty}`, \
             which `{function}` does not bound by `LogValue`"
        ),
    }
}

/// The `help` that names the fix for a log field that is not a `LogValue`, by the form of its type.
/// `None` for a concrete type that no formatting shorthand logs.
pub fn log_field_not_log_value_help(mistake: &LogFieldNotLogValue) -> Option<String> {
    let LogFieldNotLogValue { field, ty, form } = mistake;
    match form {
        LogFieldForm::Concrete { debug, display } => {
            let shorthands: Vec<String> = [(*debug, "Debug", '?'), (*display, "Display", '%')]
                .into_iter()
                .filter(|(holds, _, _)| *holds)
                .map(|(_, name, sigil)| format!("through `{name}`, as `{sigil}{field}`"))
                .collect();
            (!shorthands.is_empty()).then(|| {
                format!(
                    "with `#[handle_log]`'s macros, log it {}",
                    shorthands.join(", or ")
                )
            })
        }
        LogFieldForm::Abstract { trait_name, .. } => Some(format!(
            "bound it, as `#[uses({trait_name}<{ty}: LogValue>)]` with \
             `use cgp::core::log::LogValue;`, or as \
             `#[uses({trait_name}<{ty}: core::fmt::Debug>)]` and log it as `?{field}`"
        )),
        LogFieldForm::Generic { .. } => Some(format!(
            "bound it, as `{ty}: LogValue` with `use cgp::core::log::LogValue;`, or as \
             `{ty}: core::fmt::Debug` and log it as `?{field}`"
        )),
    }
}

/// Plans a `?` on a foreign error (`[CGP-E080]`).
#[cgp_impl(new PlanQuestionMarkOnForeignError)]
impl ClassPlanner<QuestionMarkOnForeignError> {
    fn plan_class(&self, class: &QuestionMarkOnForeignError) -> ClassPlan {
        ClassPlan {
            header: plan_question_mark_on_foreign_error(class),
            notes: Vec::new(),
            helps: vec![question_mark_on_foreign_error_help(class)],
        }
    }

    fn span_policy(&self, _class: &QuestionMarkOnForeignError) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Plans an untyped `.raise_error()` whose source nothing declares (`[CGP-E081]`).
#[cgp_impl(new PlanUntypedRaise)]
impl ClassPlanner<UntypedRaise> {
    fn plan_class(&self, class: &UntypedRaise) -> ClassPlan {
        ClassPlan {
            header: plan_untyped_raise(class),
            notes: Vec::new(),
            helps: vec![untyped_raise_help(class)],
        }
    }

    fn span_policy(&self, _class: &UntypedRaise) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Plans a `.wrap_error()` on a foreign error (`[CGP-E082]`).
#[cgp_impl(new PlanWrapForeignError)]
impl ClassPlanner<WrapForeignError> {
    fn plan_class(&self, class: &WrapForeignError) -> ClassPlan {
        ClassPlan {
            header: plan_wrap_foreign_error(class),
            notes: Vec::new(),
            helps: vec![wrap_foreign_error_help(class)],
        }
    }

    fn span_policy(&self, _class: &WrapForeignError) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Plans a log field that is not a `LogValue` (`[CGP-E083]`), with a help when the tool can state a
/// fix.
#[cgp_impl(new PlanLogFieldNotLogValue)]
impl ClassPlanner<LogFieldNotLogValue> {
    fn plan_class(&self, class: &LogFieldNotLogValue) -> ClassPlan {
        ClassPlan {
            header: plan_log_field_not_log_value(class),
            notes: Vec::new(),
            helps: log_field_not_log_value_help(class).into_iter().collect(),
        }
    }

    fn span_policy(&self, _class: &LogFieldNotLogValue) -> SpanPolicy {
        SpanPolicy::Primary
    }
}
