//! The provider that merges two routes to each cause that carries several facts for its `help`s, or
//! a fact that only confirms a fix, in a module for each domain without a crate of its own. A cause
//! whose one fact names a fix takes [`KeepAgreedField`](cargo_cgp_cause::KeepAgreedField).
//! [`SharedWordings`](super::SharedWordings) wires each to its cause.

mod dispatch;
mod errors;
mod fields;
mod providers;

pub use dispatch::*;
pub use errors::*;
pub use fields::*;
pub use providers::*;
