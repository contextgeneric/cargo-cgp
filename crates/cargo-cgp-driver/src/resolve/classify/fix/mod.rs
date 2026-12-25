//! What the decisions on a fix ask of the compiler, for the `help` of a leaf. A module answers for
//! one decision, or for a few that share a subject.

mod dispatch_mismatch;
mod dyn_field;
mod near_miss;
mod required_type;
mod similar_variant;

pub use dispatch_mismatch::*;
pub use dyn_field::*;
pub use near_miss::*;
pub use required_type::*;
pub use similar_variant::*;
