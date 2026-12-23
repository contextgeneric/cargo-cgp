//! The provider for each question that only a few causes answer, in a module for each domain that
//! has one. [`SharedWordings`](super::SharedWordings) wires each to its causes, and every other
//! cause to [`LeaveUnchanged`](super::LeaveUnchanged) or [`AnswerNo`](super::AnswerNo).

mod data;
mod providers;
mod wiring;

pub use data::*;
pub use providers::*;
pub use wiring::*;
