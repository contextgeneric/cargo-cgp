//! The provider for each question that only a few causes answer, in a module for each domain that
//! has one. [`SharedWordings`](super::SharedWordings) wires each to its causes, and every other
//! cause to [`LeaveUnchanged`](super::LeaveUnchanged).

mod data;

pub use data::*;
