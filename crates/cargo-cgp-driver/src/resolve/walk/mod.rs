//! Walking the wiring's dependency graph down to each terminal root cause: `leaves` drives the
//! recursion and `vocabulary` decides which obligations it walks into. `machinery` answers what the
//! walk alone asks of the compiler, with the readers that others share in the [query
//! layer](crate::resolve::query).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/walk.md`.

mod fact_wiring;
mod leaves;
mod machinery;
mod vocabulary;

pub use leaves::*;
pub use machinery::*;
pub use vocabulary::*;
