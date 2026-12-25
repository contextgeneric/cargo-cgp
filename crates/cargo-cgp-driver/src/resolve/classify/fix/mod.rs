//! What the decisions on a fix ask of the compiler, for the `help` of a leaf. A module answers for
//! one decision, or for a few that share a subject.

mod adapter;
mod core_provider;
mod dispatch_mismatch;
mod dyn_field;
mod hand_wiring;
mod key_segment;
mod near_miss;
mod other_arguments;
mod provided_components;
mod required_type;
mod routing;
mod similar_variant;

pub use adapter::*;
pub use core_provider::*;
pub use dispatch_mismatch::*;
pub use dyn_field::*;
pub use hand_wiring::*;
pub use key_segment::*;
pub use near_miss::*;
pub use other_arguments::*;
pub use provided_components::*;
pub use required_type::*;
pub use routing::*;
pub use similar_variant::*;
