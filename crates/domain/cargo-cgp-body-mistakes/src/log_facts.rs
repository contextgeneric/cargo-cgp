//! What the decision on a log field asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cgp::prelude::*;

use crate::HasBodySiteType;

/// What the decision reads of a log call, over the context's types.
#[cgp_module(HasLogFieldType)]
#[use_type(HasTyType.Ty, HasBodySiteType.BodySite)]
pub mod log_field_types {
    use super::{HasBodySiteType, HasTyType};

    /// A field of a log call.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct LogField {
        /// Where the call stands.
        pub site: BodySite,
        /// The position of the field in its call, from zero.
        pub position: usize,
        /// The type of the field's value without its references, or `None` when the type cannot be
        /// read without the compiler's type check. A parameter of the function has the type that
        /// the function writes for it, where an associated type stays one, whatever it stands for.
        ///
        /// Lifetimes are erased, also one of the function that stands inside the type of a
        /// parameter, as in `Option<&str>`. So the type meets the precondition of
        /// [`is_log_value`](super::CanCheckLogValue::is_log_value).
        pub ty: Option<Ty>,
    }
}

/// Listing the fields of the log call at a place.
#[cgp_component(LogFieldLister)]
#[use_type(HasSpanType.Span, HasLogFieldType.LogField)]
pub trait CanListLogFields {
    /// The fields of the log call at `caret`, in the order of the source. `#[handle_log]` puts what
    /// it writes for a call at the call's `!`, where the caret is too. A call without fields gives
    /// none, and so does a place without a log call.
    ///
    /// When a macro of the program writes the log call, every log call that the same use of that
    /// macro writes counts, in the order of the crate's bodies. So a position can stand there
    /// twice.
    fn log_fields_at(&self, caret: Span) -> Vec<LogField>;
}

/// Listing the keys of the log call at a place.
#[cgp_component(LogKeyLister)]
#[use_type(HasSpanType.Span)]
pub trait CanListLogKeys {
    /// The keys of each log call that counts for `caret`, as
    /// [`log_fields_at`](CanListLogFields::log_fields_at) has them, one list for each call and in
    /// the order of the crate's bodies. A key stands at the position of its field.
    fn log_keys_at(&self, caret: Span) -> Vec<Vec<String>>;
}

/// Checking whether a type can be logged.
#[cgp_component(LogValueChecker)]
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
