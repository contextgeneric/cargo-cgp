//! What the decision on a log field asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cgp::prelude::*;

use crate::HasBodySiteType;

/// What the decision reads of a log call, over the context's types.
#[cgp_module(HasLogCallTypes)]
#[use_type(HasTyType.Ty, HasBodySiteType.BodySite)]
pub mod log_call_types {
    use super::{HasBodySiteType, HasTyType};

    /// A log call, with the fields that it records as they are.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct LogCall {
        /// Where the call stands.
        pub site: BodySite,
        /// The fields, in the order of the source. One with a shorthand, as `?user` or
        /// `key = %value`, is left out, since its value need not be a `LogValue`.
        pub fields: Vec<LogField>,
    }

    /// A field of a log call.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct LogField {
        /// The key that the call gives the field, without the `r#` of a raw identifier.
        pub key: String,
        /// The type of the field's value without its references, or `None` when the type cannot be
        /// read without the compiler's type check. An associated type reads as the type that it
        /// stands for under the function's bounds, and stays one where they leave it open, as an
        /// abstract type, and where it stands for a struct whose definition is hidden, as the type
        /// of a `#[cgp_module]` that holds an abstract type.
        ///
        /// Lifetimes are erased, also one of the function that stands inside the type of a
        /// parameter, as in `Option<&str>`. So the type meets the precondition of
        /// [`is_log_value`](crate::CanCheckLogValue::is_log_value).
        pub ty: Option<Ty>,
        /// Whether the value is the variable or the constant that has the key for a name, a
        /// reference to it, or what it refers to.
        pub is_variable_of_key: bool,
    }
}

/// Listing the log calls at a place.
#[cgp_component(LogCallLister)]
#[prefix(@cargo_cgp.body_mistakes in DefaultNamespace)]
#[use_type(HasSpanType.Span, HasLogCallTypes.LogCall)]
pub trait CanListLogCalls {
    /// The log calls at `caret`, in the order of the crate's bodies. `#[handle_log]` puts what it
    /// writes for a call at the call's `!`, where the caret is too. A place without a log call
    /// gives none.
    ///
    /// Several calls share a place only when one use of a macro of the program repeats what writes
    /// them. Other calls of that macro, and those of another use of it, stand elsewhere.
    fn log_calls_at(&self, caret: Span) -> Vec<LogCall>;
}

/// Checking whether a type can be logged.
#[cgp_component(LogValueChecker)]
#[prefix(@cargo_cgp.body_mistakes in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanCheckLogValue {
    /// Whether `ty` implements CGP's `LogValue`, by the impls and by the bounds that `function` and
    /// the impl around it declare. Lifetimes are left out of the answer. In a program without
    /// `LogValue`, no type does.
    ///
    /// Precondition: `ty` holds no lifetime that is bound outside it. A parameter's type as the
    /// function's signature has it can hold one, as `Option<&str>`, `Name<'_>`, and the `dyn Trait`
    /// of a `&dyn Trait` do. The compiler panics on such a type.
    fn is_log_value(&self, ty: Ty, function: DefId) -> bool;
}

/// Checking how a type can be formatted.
#[cgp_component(FormattingChecker)]
#[prefix(@cargo_cgp.body_mistakes in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanCheckFormatting {
    /// Whether `ty` implements the standard `Debug`, without any bound to rely on.
    ///
    /// Precondition: that of [`is_log_value`](CanCheckLogValue::is_log_value).
    fn implements_debug(&self, ty: Ty) -> bool;

    /// Whether `ty` implements the standard `Display`, without any bound to rely on.
    ///
    /// Precondition: that of [`is_log_value`](CanCheckLogValue::is_log_value).
    fn implements_display(&self, ty: Ty) -> bool;
}
