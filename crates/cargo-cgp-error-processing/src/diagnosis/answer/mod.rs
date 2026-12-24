//! The provider for each question that one kind of cause answers from its own fields, in a module
//! for that cause's domain, unless the domain has a crate of its own.
//! [`SharedWordings`](super::SharedWordings) wires each to its cause, and every other kind to
//! [`LeaveUnchanged`](cargo_cgp_cause::LeaveUnchanged) or [`AnswerNo`](cargo_cgp_cause::AnswerNo).

mod data;
mod providers;

pub use data::*;
pub use providers::*;
