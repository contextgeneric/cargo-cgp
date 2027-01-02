//! Where in the program a mistake in a body stands.

use cargo_cgp_facts::HasDefIdType;
use cgp::prelude::*;

/// The place of an expression among the definitions of the program, over the context's types.
#[cgp_module(HasBodySiteType)]
#[use_type(HasDefIdType.DefId)]
pub mod body_site_types {
    use super::HasDefIdType;

    /// What is around an expression in a body.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct BodySite {
        /// The function that holds the expression, through any closure or `async` block, or the
        /// constant whose value holds it. A function inside another one counts by itself.
        pub function: DefId,
        /// The trait impl that the function or the constant is an item of, or `None` when it is of
        /// none. A function inside a method is of none, since the macros leave such a one as it is.
        pub impl_did: Option<DefId>,
        /// Whether a closure or an `async` block is between the function and the expression, so
        /// that a `?` there does not return from the function. The body of an `async` function is
        /// its own.
        pub in_closure: bool,
        /// Whether the function takes the context as its first parameter, as one with a receiver
        /// does, also in the impl of a provider. The magic methods in it raise and wrap errors by
        /// the traits with a context.
        pub takes_context: bool,
    }
}
