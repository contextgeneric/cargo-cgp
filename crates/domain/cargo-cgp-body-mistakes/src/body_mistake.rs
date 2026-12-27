//! The rustc-free model and wording for a mistake in a body that `#[handle_error]` or
//! `#[handle_log]` rewrites (`[CGP-E080]` to `[CGP-E083]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/body-mistakes.md`.

use cargo_cgp_item_names::{CAN_RAISE_ERROR_TRAIT, CAN_RAISE_ERROR_WITH_CONTEXT_TRAIT};
use cargo_cgp_phrase::quoted_list;
use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::{
    LOG_FIELD_NOT_LOG_VALUE, QUESTION_MARK_ON_FOREIGN_ERROR, UNTYPED_RAISE_ERROR,
    WRAP_ERROR_ON_FOREIGN_ERROR,
};

/// A foreign error, which the context's trait has to raise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceError {
    /// The type, e.g. `ParseIntError`.
    pub ty: String,
    /// How a magic method comes to raise it.
    pub raised_by: RaisedBy,
}

/// How a magic method comes to raise a source error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RaisedBy {
    /// The impl declares a raise bound for the source, so a call without a type resolves.
    DeclaredBound,
    /// The call or the attribute can name the type.
    NamedType,
    /// The source borrows, and a type at the call or in the attribute cannot leave a lifetime out.
    /// The function has to declare this bound, e.g. `for<'a> CanRaiseError<Misread<'a>>`, and call
    /// the method without a type.
    BoundOverLifetimes(String),
}

/// `[CGP-E080]`: `?` on a `Result` whose error is the foreign `source`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionMarkOnForeignError {
    /// The error that the `?` cannot convert.
    pub source: SourceError,
}

/// `[CGP-E081]`: an untyped `.raise_error()` or `.raise_and_wrap_error()` whose source type nothing
/// declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UntypedRaise {
    /// The function or method whose body holds the call, e.g. `parse_level`, or the constant whose
    /// value does.
    pub function: String,
    /// The receiver's error, when the tool reads its type. No bound declares it.
    pub source: Option<SourceError>,
    /// Whether the call also wraps the error, as `.raise_and_wrap_error()` does.
    pub wraps: bool,
}

/// `[CGP-E082]`: `.wrap_error()` on a `Result` whose error is the foreign `source`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrapForeignError {
    /// The error that the `Result` holds.
    pub source: SourceError,
}

/// `[CGP-E083]`: the fields of a log call that have one type, which is not a `LogValue`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogFieldNotLogValue {
    /// The key of the first field, e.g. `user`.
    pub field: String,
    /// The keys of the other fields with the type, in the order of the source.
    pub other_fields: Vec<String>,
    /// The type of the fields, e.g. `User`.
    pub ty: String,
    /// The form of the type, which decides the fix.
    pub form: LogFieldForm,
    /// Whether each field records the variable or the constant that has its key for a name. A
    /// shorthand, as `?user`, records nothing else.
    pub keys_are_variables: bool,
}

/// The form of the type of a log field, which decides the fix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogFieldForm {
    /// A concrete type, with the formatting traits the solver confirms for it.
    Concrete {
        /// Whether the type implements `Debug`.
        debug: bool,
        /// Whether the type implements `Display`.
        display: bool,
    },
    /// An associated type, such as an abstract type that the function imports from `trait_name`.
    Abstract {
        /// The function whose body logs the fields.
        function: String,
        /// The trait of the context that declares the type, e.g. `HasUserType`, or `None` when it
        /// is the type of another parameter, which no bound on the context reaches.
        trait_name: Option<String>,
    },
    /// A generic parameter of the function.
    Generic {
        /// The function whose body logs the fields.
        function: String,
        /// Whether the parameter has a name to bound it by, which an `impl Trait` lacks.
        is_named: bool,
    },
}

/// The end of a `help` that says to declare the bound over the lifetimes of `source`, or an empty
/// text when it needs none.
fn declare_bound_text(source: &SourceError) -> String {
    match &source.raised_by {
        RaisedBy::BoundOverLifetimes(bound) => {
            format!(", and declare the type for every lifetime, as `#[uses({bound})]`")
        }
        RaisedBy::DeclaredBound | RaisedBy::NamedType => String::new(),
    }
}

/// The bound by which a context raises the source `ty`, over each of `lifetimes`, as
/// `for<'a> CanRaiseErrorWithContext<Misread<'a>>` for a function that takes the context.
pub fn raise_bound_text(lifetimes: &[String], ty: &str, takes_context: bool) -> String {
    let trait_name = if takes_context {
        CAN_RAISE_ERROR_WITH_CONTEXT_TRAIT
    } else {
        CAN_RAISE_ERROR_TRAIT
    };
    format!("for<{}> {trait_name}<{ty}>", lifetimes.join(", "))
}

/// The keys of the fields that `mistake` is about.
fn log_field_keys(mistake: &LogFieldNotLogValue) -> Vec<String> {
    let first = core::iter::once(&mistake.field);
    first.chain(&mistake.other_fields).cloned().collect()
}

/// Plans a `?` on a foreign error (`[CGP-E080]`).
#[cgp_impl(new PlanQuestionMarkOnForeignError)]
#[default_impl(QuestionMarkOnForeignError in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<QuestionMarkOnForeignError> {
    fn plan_class(&self, mistake: &QuestionMarkOnForeignError) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{QUESTION_MARK_ON_FOREIGN_ERROR}] `?` cannot convert a `{}` into the context's \
                 abstract `Error`",
                mistake.source.ty
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &QuestionMarkOnForeignError) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a `?` on a foreign error: the magic method that raises it. The help names the
/// attribute of that method, so it holds whether or not the body already has the attribute, as each
/// help of a body mistake does.
#[cgp_impl(new HelpQuestionMarkOnForeignError)]
#[default_impl(QuestionMarkOnForeignError in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<QuestionMarkOnForeignError> {
    fn class_helps(&self, mistake: &QuestionMarkOnForeignError) -> Vec<String> {
        let source = &mistake.source;
        let call = match source.raised_by {
            // An untyped `.raise_error()` would fail next without a declared source.
            RaisedBy::NamedType => format!(".raise_error::<{}>()?", source.ty),
            RaisedBy::DeclaredBound | RaisedBy::BoundOverLifetimes(_) => {
                ".raise_error()?".to_owned()
            }
        };
        vec![format!(
            "raise it with `{call}`, a magic method of `#[handle_error]`{}",
            declare_bound_text(source)
        )]
    }
}

/// Plans an untyped `.raise_error()` whose source nothing declares (`[CGP-E081]`).
#[cgp_impl(new PlanUntypedRaise)]
#[default_impl(UntypedRaise in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<UntypedRaise> {
    fn plan_class(&self, mistake: &UntypedRaise) -> ClassPlan {
        let method = if mistake.wraps {
            "raise_and_wrap_error"
        } else {
            "raise_error"
        };
        ClassPlan {
            header: format!(
                "[{UNTYPED_RAISE_ERROR}] `.{method}()` raises a source error type that `{}` does not declare",
                mistake.function
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &UntypedRaise) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with an untyped `.raise_error()`: the type in the attribute or at the call, or the bound
/// that a source which borrows needs.
#[cgp_impl(new HelpUntypedRaise)]
#[default_impl(UntypedRaise in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<UntypedRaise> {
    fn class_helps(&self, mistake: &UntypedRaise) -> Vec<String> {
        if let Some(SourceError {
            raised_by: RaisedBy::BoundOverLifetimes(bound),
            ..
        }) = &mistake.source
        {
            return vec![format!(
                "declare the type for every lifetime, as `#[uses({bound})]`"
            )];
        }
        let source = mistake.source.as_ref().map_or("E", |source| &source.ty);
        let call = if mistake.wraps {
            format!(".raise_and_wrap_error::<{source}>(…)")
        } else {
            format!(".raise_error::<{source}>()")
        };
        vec![format!(
            "list the type in the attribute, as `#[handle_error({source})]`, or name it at the \
             call, as `{call}`"
        )]
    }
}

/// Plans a `.wrap_error()` on a foreign error (`[CGP-E082]`).
#[cgp_impl(new PlanWrapForeignError)]
#[default_impl(WrapForeignError in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<WrapForeignError> {
    fn plan_class(&self, mistake: &WrapForeignError) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{WRAP_ERROR_ON_FOREIGN_ERROR}] `.wrap_error()` wraps the context's abstract \
                 `Error`, but this `Result` holds a `{}`",
                mistake.source.ty
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &WrapForeignError) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a `.wrap_error()` on a foreign error: the one call that raises and wraps it.
#[cgp_impl(new HelpWrapForeignError)]
#[default_impl(WrapForeignError in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<WrapForeignError> {
    fn class_helps(&self, mistake: &WrapForeignError) -> Vec<String> {
        let source = &mistake.source;
        let call = match source.raised_by {
            RaisedBy::NamedType => format!(".raise_and_wrap_error::<{}>(…)", source.ty),
            RaisedBy::DeclaredBound | RaisedBy::BoundOverLifetimes(_) => {
                ".raise_and_wrap_error(…)".to_owned()
            }
        };
        vec![format!(
            "raise and wrap it in one call: replace `.wrap_error(…)` with `{call}`{}",
            declare_bound_text(source)
        )]
    }
}

/// Plans the log fields of a type that is not a `LogValue` (`[CGP-E083]`).
#[cgp_impl(new PlanLogFieldNotLogValue)]
#[default_impl(LogFieldNotLogValue in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<LogFieldNotLogValue> {
    fn plan_class(&self, mistake: &LogFieldNotLogValue) -> ClassPlan {
        let LogFieldNotLogValue { ty, form, .. } = mistake;
        let keys = log_field_keys(mistake);
        let fields = match mistake.other_fields.as_slice() {
            [] => format!("the log field {} has", quoted_list(&keys)),
            _ => format!("the log fields {} have", quoted_list(&keys)),
        };
        let header = match form {
            LogFieldForm::Concrete { .. } => format!(
                "[{LOG_FIELD_NOT_LOG_VALUE}] {fields} the type `{ty}`, which is not a `LogValue`"
            ),
            LogFieldForm::Abstract { function, .. } => format!(
                "[{LOG_FIELD_NOT_LOG_VALUE}] {fields} the abstract type `{ty}`, which `{function}` \
                 does not bound by `LogValue`"
            ),
            LogFieldForm::Generic { function, .. } => format!(
                "[{LOG_FIELD_NOT_LOG_VALUE}] {fields} the generic type `{ty}`, which `{function}` \
                 does not bound by `LogValue`"
            ),
        };
        ClassPlan {
            header,
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &LogFieldNotLogValue) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with log fields whose type is not a `LogValue`, by the form of the type. There is no help
/// for a concrete type that no formatting shorthand logs, nor where a part of the help cannot be
/// written: the shorthand of a key that is not the value's name, or the bound of a type that has no
/// name, or whose trait is not one of the context's.
#[cgp_impl(new HelpLogFieldNotLogValue)]
#[default_impl(LogFieldNotLogValue in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<LogFieldNotLogValue> {
    fn class_helps(&self, mistake: &LogFieldNotLogValue) -> Vec<String> {
        let LogFieldNotLogValue { ty, form, .. } = mistake;
        if !mistake.keys_are_variables {
            return Vec::new();
        }
        let keys = log_field_keys(mistake);
        let them = if mistake.other_fields.is_empty() {
            "it"
        } else {
            "them"
        };
        let with_sigil = |sigil: char| {
            let shorthands: Vec<String> = keys.iter().map(|key| format!("{sigil}{key}")).collect();
            quoted_list(&shorthands)
        };
        let help = match form {
            LogFieldForm::Concrete { debug, display } => {
                let shorthands: Vec<String> = [(*debug, "Debug", '?'), (*display, "Display", '%')]
                    .into_iter()
                    .filter(|(holds, _, _)| *holds)
                    .map(|(_, name, sigil)| format!("through `{name}`, as {}", with_sigil(sigil)))
                    .collect();
                (!shorthands.is_empty()).then(|| {
                    format!(
                        "with `#[handle_log]`'s macros, log {them} {}",
                        shorthands.join(", or ")
                    )
                })
            }
            LogFieldForm::Abstract { trait_name, .. } => trait_name.as_ref().map(|trait_name| {
                format!(
                    "bound it, as `#[uses({trait_name}<{ty}: LogValue>)]` with `use \
                     cgp::core::log::LogValue;`, or as `#[uses({trait_name}<{ty}: \
                     core::fmt::Debug>)]` and log {them} as {}",
                    with_sigil('?')
                )
            }),
            LogFieldForm::Generic { is_named, .. } => is_named.then(|| {
                format!(
                    "bound it, as `{ty}: LogValue` with `use cgp::core::log::LogValue;`, or as \
                     `{ty}: core::fmt::Debug` and log {them} as {}",
                    with_sigil('?')
                )
            }),
        };
        help.into_iter().collect()
    }
}
