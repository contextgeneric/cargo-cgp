//! Classifying the terminal leaf a dependency chain bottoms out on.
//!
//! Once the [walk](crate::resolve::walk) reaches a terminal predicate, this module turns it into
//! the rustc-free [`Leaf`](cargo_cgp_leaf::Leaf) the emitter words. `leaf` lists the cases of the
//! domains in the order in which they are asked. One of them drops a terminal that is a routing
//! dead-end rather than a root cause.
//!
//! The crate of each domain of causes decides its own leaves, and asks the compiler's context for
//! what it needs. `fact_wiring` wires these answers on the context, and the other modules give
//! them, those on a fix in `fix`.

mod borrow_shape;
mod copied_field;
mod data;
mod dispatch_payload;
mod error_kind;
mod fact_wiring;
mod field;
mod fix;
mod known;
mod leaf;
mod namespace_lookup;
mod printed_bound;
mod reportable;

pub use borrow_shape::*;
pub use copied_field::*;
pub use data::*;
pub use dispatch_payload::*;
pub use error_kind::*;
pub use field::*;
pub use fix::*;
pub use known::*;
pub use namespace_lookup::*;
pub use printed_bound::*;
pub use reportable::*;
