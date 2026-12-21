//! The rustc-free decision, model, and wording for a mistake in a body that `#[handle_error]` or
//! `#[handle_log]` rewrites (`[CGP-E080]` to `[CGP-E083]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/driver/diagnostic-reshapes.md`.

use crate::code::{
    LOG_FIELD_NOT_LOG_VALUE, QUESTION_MARK_ON_FOREIGN_ERROR, UNTYPED_RAISE_ERROR,
    WRAP_ERROR_ON_FOREIGN_ERROR,
};

/// The rustc error a body mistake arrives as, read from the diagnostic's code and message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodySignal {
    /// The `E0277` of a `?` that cannot convert its error with `From`.
    QuestionMarkConversion,
    /// An `E0277` on `CanRaiseErrorWithContext<_>` or `CanRaiseError<_>`.
    UntypedRaise,
    /// An `E0308` at a `.wrap_error` call.
    WrapErrorMismatch,
    /// An `E0277` on `LogValue`.
    LogValueBound,
}

/// What the driver reads about a body mistake's signal, each by `DefId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyMistakeFacts {
    /// The signal the diagnostic carries.
    pub signal: BodySignal,
    /// Whether the caret sits in an impl that `#[cgp_fn]`, `#[cgp_impl]`, or `#[cgp_module]`
    /// lowered, the hosts of `#[handle_error]` and `#[handle_log]`.
    pub in_host_body: bool,
    /// Whether the signal's own confirmation holds: the `?`'s target is the projection
    /// `HasErrorType::Error` on the impl's context; the bound's trait is `cgp-error`'s raise trait
    /// over an inference variable; the call at the caret names `cgp-error`'s wrap trait; or the
    /// bound's trait is `cgp-log-extra`'s `LogValue` on a field of a log call at the caret.
    pub confirmed: bool,
}

/// The code a body mistake reads as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyMistakeKind {
    /// `[CGP-E080]`: `?` on a foreign error.
    QuestionMarkOnForeignError,
    /// `[CGP-E081]`: an untyped `.raise_error()` whose source nothing declares.
    UntypedRaise,
    /// `[CGP-E082]`: `.wrap_error()` on a foreign error.
    WrapForeignError,
    /// `[CGP-E083]`: a log field that is not a `LogValue`.
    LogFieldNotLogValue,
}

/// The body mistake that the facts confirm, or `None`.
///
/// Postcondition: `Some` exactly when `facts.in_host_body && facts.confirmed`, and then the kind
/// that `facts.signal` names, one kind for each signal.
pub fn body_mistake(facts: BodyMistakeFacts) -> Option<BodyMistakeKind> {
    if !(facts.in_host_body && facts.confirmed) {
        return None;
    }
    Some(match facts.signal {
        BodySignal::QuestionMarkConversion => BodyMistakeKind::QuestionMarkOnForeignError,
        BodySignal::UntypedRaise => BodyMistakeKind::UntypedRaise,
        BodySignal::WrapErrorMismatch => BodyMistakeKind::WrapForeignError,
        BodySignal::LogValueBound => BodyMistakeKind::LogFieldNotLogValue,
    })
}

/// A recognized body mistake, with the names its wording needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyMistake {
    /// `[CGP-E080]`: `?` on a `Result` whose error is the foreign `source`.
    QuestionMarkOnForeignError {
        /// The error type the `?` cannot convert, e.g. `ParseIntError`.
        source: String,
        /// Whether the impl declares a raise bound for `source`, so an untyped `.raise_error()`
        /// resolves.
        declared: bool,
    },
    /// `[CGP-E081]`: an untyped `.raise_error()` whose source type nothing declares.
    UntypedRaise {
        /// The function or method whose body holds the call, e.g. `parse_level`.
        function: String,
        /// The receiver's error type, when the tool reads it.
        source: Option<String>,
    },
    /// `[CGP-E082]`: `.wrap_error()` on a `Result` whose error is the foreign `source`.
    WrapForeignError {
        /// The error type the `Result` holds, e.g. `ParseIntError`.
        source: String,
    },
    /// `[CGP-E083]`: a log field whose type is not a `LogValue`.
    LogFieldNotLogValue {
        /// The field's key, e.g. `user`.
        field: String,
        /// The field's type as the body writes it, e.g. `User`.
        ty: String,
        /// The form of the type, which decides the fix.
        form: LogFieldForm,
    },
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

/// Word a [`BodyMistake`] into the coded header that replaces rustc's message.
pub fn plan_body_mistake(mistake: &BodyMistake) -> String {
    match mistake {
        BodyMistake::QuestionMarkOnForeignError { source, .. } => format!(
            "[{QUESTION_MARK_ON_FOREIGN_ERROR}] `?` cannot convert a `{source}` into the context's \
             abstract `Error`"
        ),
        BodyMistake::UntypedRaise { function, .. } => format!(
            "[{UNTYPED_RAISE_ERROR}] `.raise_error()` raises a source error type that `{function}` \
             does not declare"
        ),
        BodyMistake::WrapForeignError { source } => format!(
            "[{WRAP_ERROR_ON_FOREIGN_ERROR}] `.wrap_error()` wraps the context's abstract `Error`, \
             but this `Result` holds a `{source}`"
        ),
        BodyMistake::LogFieldNotLogValue { field, ty, form } => match form {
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
        },
    }
}

/// The `help`s that name a [`BodyMistake`]'s fix. Each names the attribute whose magic method or
/// macro it uses, so it holds whether or not the body already carries the attribute.
pub fn body_mistake_helps(mistake: &BodyMistake) -> Vec<String> {
    match mistake {
        BodyMistake::QuestionMarkOnForeignError { source, declared } => {
            // An untyped `.raise_error()` would fail next without a declared source.
            let call = if *declared {
                ".raise_error()?".to_owned()
            } else {
                format!(".raise_error::<{source}>()?")
            };
            vec![format!(
                "raise it with `{call}`, a magic method of `#[handle_error]`"
            )]
        }
        BodyMistake::UntypedRaise { source, .. } => {
            let source = source.as_deref().unwrap_or("E");
            vec![format!(
                "list the type in the attribute, as `#[handle_error({source})]`, or name it at the \
                 call, as `.raise_error::<{source}>()`"
            )]
        }
        BodyMistake::WrapForeignError { source } => vec![format!(
            "raise and wrap it in one call: replace `.wrap_error(…)` with \
             `.raise_and_wrap_error::<{source}>(…)`"
        )],
        BodyMistake::LogFieldNotLogValue { field, ty, form } => log_field_helps(field, ty, form),
    }
}

/// The `help`s for a log field that is not a `LogValue`, by the form of its type.
fn log_field_helps(field: &str, ty: &str, form: &LogFieldForm) -> Vec<String> {
    match form {
        LogFieldForm::Concrete { debug, display } => {
            let shorthands: Vec<String> = [(*debug, "Debug", '?'), (*display, "Display", '%')]
                .into_iter()
                .filter(|(holds, _, _)| *holds)
                .map(|(_, name, sigil)| format!("through `{name}`, as `{sigil}{field}`"))
                .collect();
            if shorthands.is_empty() {
                return Vec::new();
            }
            vec![format!(
                "with `#[handle_log]`'s macros, log it {}",
                shorthands.join(", or ")
            )]
        }
        LogFieldForm::Abstract { trait_name, .. } => vec![format!(
            "bound it, as `#[uses({trait_name}<{ty}: LogValue>)]` with \
             `use cgp::core::log::LogValue;`, or as \
             `#[uses({trait_name}<{ty}: core::fmt::Debug>)]` and log it as `?{field}`"
        )],
        LogFieldForm::Generic { .. } => vec![format!(
            "bound it, as `{ty}: LogValue` with `use cgp::core::log::LogValue;`, or as \
             `{ty}: core::fmt::Debug` and log it as `?{field}`"
        )],
    }
}
