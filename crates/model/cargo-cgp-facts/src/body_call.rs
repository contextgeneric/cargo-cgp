//! The question of which calls the bodies of the program have at a place.

use cgp::prelude::*;

use crate::{HasDefIdType, HasSpanType};

/// The type of a call's identity: `HirId` on the compiler's context.
#[cgp_type]
pub trait HasCallType {
    /// The identity of a call expression in the program.
    type Call: Copy;
}

/// What a decision reads of a call, over the context's types.
#[cgp_module(HasBodyCallTypes)]
#[use_type(HasDefIdType.DefId, HasCallType.Call)]
pub mod body_call_types {
    use super::{HasCallType, HasDefIdType};

    /// A type as the program writes it.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum WrittenType {
        /// A type parameter by itself. In a provider's impl, `Self` is one too, since the macro
        /// writes the context's parameter for it.
        Param(DefId),
        /// The `Self` of an impl, which is given.
        ImplSelf(DefId),
        /// Another path that names a definition, such as a struct or a type alias.
        Definition,
        /// Any other type, such as a primitive or a reference.
        Other,
    }

    /// A use of a function in the body of another: a call, or a function that is passed on without
    /// one, as in `map(Self::greet)`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct BodyCall {
        /// The call itself, or the path of a function that is passed on.
        pub call: Call,
        /// The name of the function.
        pub function: String,
        /// The type before the function's name, as in `Self::greet(…)`, or `None` for the call of a
        /// method, `self.greet()`.
        pub qualifier: Option<WrittenType>,
        /// The trait impl whose function holds the call, also in a closure or an `async` block, or
        /// `None` when no impl's does. A function inside that one cannot use the parameters of the
        /// impl, so its calls are in none.
        pub impl_did: Option<DefId>,
    }
}

/// Listing the calls at a place.
#[cgp_component(BodyCallLister)]
#[use_type(HasSpanType.Span, HasBodyCallTypes.BodyCall)]
pub trait CanListBodyCalls {
    /// The calls in this crate whose function's name overlaps `caret`, in the order of the crate's
    /// bodies, where a closure has a body of its own. Within a body, an outer call stands before
    /// those in its arguments. The calls that one macro writes can share a place.
    ///
    /// A method call counts, and so does a call through a type, `Type::function(…)`. A function
    /// that is passed on through its type, as in `map(Type::function)`, counts as a call that gives
    /// no arguments. The constant `Type::LIMIT` is written alike, and counts too. A call of a
    /// function by its path, or of a function in a variable, does not count.
    fn body_calls_at(&self, caret: Span) -> Vec<BodyCall>;
}
