//! The provider that merges two routes to each cause that carries several facts for its `help`s, in
//! a module for each domain of causes. A cause that carries one takes
//! [`KeepAgreedField`](super::KeepAgreedField). [`SharedWordings`](super::SharedWordings) wires
//! each to its cause.

mod dispatch;
mod errors;
mod fields;
mod providers;
mod wiring;

pub use dispatch::*;
pub use errors::*;
pub use fields::*;
pub use providers::*;
pub use wiring::*;
