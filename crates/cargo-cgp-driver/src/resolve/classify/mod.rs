//! Classifying the terminal leaf a dependency chain bottoms out on.
//!
//! Once the [walk](crate::resolve::walk) reaches a terminal predicate, this module turns it into
//! the rustc-free [`Leaf`](cargo_cgp_leaf::Leaf) the emitter words. `leaf` lists the cases of the
//! domains in the order in which they are asked. One of them drops a terminal that is a routing
//! dead-end rather than a root cause.
//!
//! The crate of each domain of causes decides its own leaves, and asks the compiler's context for
//! what it needs. `fact_wiring` wires these answers on the context.

mod error_kind;
mod fact_wiring;
mod leaf;

pub use error_kind::*;
