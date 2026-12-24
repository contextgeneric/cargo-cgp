//! The provider that gives the helps of each cause that calls for one, and the headline it shares,
//! in a module for each domain without a crate of its own.
//! [`SharedWordings`](super::SharedWordings) wires each to its cause.

mod dispatch;
mod errors;

pub use dispatch::*;
pub use errors::*;
