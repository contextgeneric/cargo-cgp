//! What the decisions on a mistake with an error ask of the compiler.

use cargo_cgp_facts::{HasCallType, HasDefIdType, HasSpanType, HasTyType};
use cgp::prelude::*;

use crate::HasBodySiteType;

/// Which of the calls that `#[handle_error]` writes a call is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCallKind {
    /// A raise whose source type is written as `_`, as for `.raise_error()` without a type, and
    /// that stands in no wrap.
    UntypedRaise,
    /// Such a raise whose error a wrap takes at once, as for `.raise_and_wrap_error(…)` without a
    /// type.
    UntypedRaiseAndWrap,
    /// A wrap, as for `.wrap_error(…)`.
    Wrap,
}

/// What the decisions read of a body that handles errors, over the context's types.
#[cgp_module(HasErrorBodyTypes)]
#[use_type(HasTyType.Ty, HasCallType.Call, HasBodySiteType.BodySite)]
pub mod error_body_types {
    use super::{ErrorCallKind, HasBodySiteType, HasCallType, HasTyType};

    /// A `?` in a body.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct QuestionMark {
        /// Where the `?` stands.
        pub site: BodySite,
        /// The error type of the `Result` that the `?` is on, or `None` when the type cannot be
        /// read without the compiler's type check, or is no `Result`. Lifetimes are erased.
        pub error: Option<Ty>,
    }

    /// A call of one of CGP's traits that raise and wrap errors.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ErrorCall {
        /// The call itself.
        pub call: Call,
        /// Where the call stands.
        pub site: BodySite,
        /// Which call it is.
        pub kind: ErrorCallKind,
        /// How many bytes of the source the call covers.
        pub length: u32,
    }
}

/// Listing the `?`s at a place.
#[cgp_component(QuestionMarkLister)]
#[prefix(@cargo_cgp.body_mistakes in DefaultNamespace)]
#[use_type(HasSpanType.Span, HasErrorBodyTypes.QuestionMark)]
pub trait CanListQuestionMarks {
    /// Every `?` of this crate that ends where `caret` does, with `caret` inside the expression
    /// that it closes. They stand in the order of the crate's bodies, where a closure has a body of
    /// its own, and in one body an outer expression stands before those inside it. The `?`s that
    /// one macro writes can share a place.
    fn question_marks_at(&self, caret: Span) -> Vec<QuestionMark>;
}

/// Listing the calls that raise or wrap an error at a place.
#[cgp_component(ErrorCallLister)]
#[prefix(@cargo_cgp.body_mistakes in DefaultNamespace)]
#[use_type(HasSpanType.Span, HasErrorBodyTypes.ErrorCall)]
pub trait CanListErrorCalls {
    /// The calls of this crate that overlap `caret` and are of one of the [kinds](ErrorCallKind),
    /// in the order of the crate's bodies, where a closure has a body of its own. In one body, an
    /// outer call stands before those inside it. The calls that one macro writes can share a place.
    ///
    /// Such a call names a trait of CGP's own crate through a path with its `Self` type, as in
    /// `<Self as CanRaiseError<_>>::raise_error(…)`. The program can write it by hand too. A trait
    /// of the program with the same name does not count, and neither does a raise that names its
    /// source type.
    fn error_calls_at(&self, caret: Span) -> Vec<ErrorCall>;
}

/// Reading the error that a raise or wrap call is about.
#[cgp_component(MatchedErrorReader)]
#[prefix(@cargo_cgp.body_mistakes in DefaultNamespace)]
#[use_type(HasCallType.Call, HasTyType.Ty)]
pub trait CanReadMatchedError {
    /// The error type of the `Result` whose error `call` raises or wraps, or `None` when it cannot
    /// be read. Lifetimes are erased.
    ///
    /// `#[handle_error]` writes a magic method as a `match` on its receiver, with the call on the
    /// error that the arm of an `Err` binds. So the error has to be a name that such a pattern of a
    /// `match` binds, and the value of that `match` a `Result` whose type can be read without the
    /// compiler's type check. A `match` of the program around the call does not count.
    fn matched_error(&self, call: Call) -> Option<Ty>;
}

/// Reading the error that a function returns.
#[cgp_component(ReturnedErrorReader)]
#[prefix(@cargo_cgp.body_mistakes in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadReturnedError {
    /// The error type of the `Result` that `function` declares to return, or `None` when it returns
    /// another type. For an `async` function, that is the `Result` that its future gives. A type
    /// alias reads as its type, and an associated type as the `Result` that it stands for under the
    /// function's bounds. The error itself stays an associated type where the function writes one.
    /// Lifetimes are erased. A definition without a signature, such as a constant, gives `None`
    /// too.
    ///
    /// Precondition: `function` is no closure. The compiler panics on one.
    fn returned_error(&self, function: DefId) -> Option<Ty>;
}

/// Recognizing the trait of the abstract error.
#[cgp_component(ErrorTraitRecognizer)]
#[prefix(@cargo_cgp.body_mistakes in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeErrorTrait {
    /// Whether `trait_did` is CGP's own `HasErrorType`. A trait of the program with the same name
    /// is not.
    fn is_error_type_trait(&self, trait_did: DefId) -> bool;
}

/// Listing the errors that an impl can raise.
#[cgp_component(RaisedSourceLister)]
#[prefix(@cargo_cgp.body_mistakes in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanListRaisedSources {
    /// The source types of the bounds that the impl `impl_did` states by CGP's trait that raises an
    /// error with a context, or by the one without when `with_context` is false. They stand in the
    /// compiler's order of the bounds, one for each bound, so a source can stand there twice.
    /// Lifetimes are erased, also one that the bound itself ranges over, as in
    /// `for<'a> CanRaiseError<Misread<'a>>`.
    ///
    /// The type that a bound is on does not count. A bound that only follows from another one, as
    /// from the supertrait of a trait in `#[uses]`, is not listed. A source that the bound writes
    /// as an associated type stays that associated type, whatever it stands for.
    fn raised_sources(&self, impl_did: DefId, with_context: bool) -> Vec<Ty>;
}

/// Writing a type that borrows as a bound can.
#[cgp_component(LifetimeNamer)]
#[prefix(@cargo_cgp.body_mistakes in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanNameLifetimes {
    /// `source` with a name in place of each lifetime that was erased from it, and those names, as
    /// `'a`, in the order of the type. `None` for a type without an erased lifetime.
    ///
    /// The type of an owned trait object, as `Box<dyn Error>`, borrows nothing, so its lifetime
    /// stays out. The result is for a message alone.
    fn with_named_lifetimes(&self, source: Ty) -> Option<(Vec<String>, Ty)>;
}
