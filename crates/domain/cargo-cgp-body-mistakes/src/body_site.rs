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
        /// The nearest trait impl around the function, or `None` when it is in none.
        pub impl_did: Option<DefId>,
        /// Whether a closure or an `async` body is between the function and the expression.
        pub in_closure: bool,
    }
}
