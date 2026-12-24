//! The provider for each question that one kind of cause answers from its own fields, in a module
//! for that cause's domain. [`SharedWordings`](super::SharedWordings) wires each to its cause, and
//! every other kind to [`LeaveUnchanged`](cargo_cgp_cause::LeaveUnchanged) or
//! [`AnswerNo`](cargo_cgp_cause::AnswerNo).

mod data;
mod providers;
mod wiring;

pub use data::*;
pub use providers::*;
pub use wiring::*;
