//! What the decisions on a fix ask of the compiler, for the `help` of a leaf. A module answers for
//! one decision, or for a few that share a subject.

mod dispatch_mismatch;
mod similar_variant;

pub use dispatch_mismatch::*;
pub use similar_variant::*;
