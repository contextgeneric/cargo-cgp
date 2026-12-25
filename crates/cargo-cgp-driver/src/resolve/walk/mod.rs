//! Walking the wiring's dependency graph down to each terminal root cause: `leaves` drives the
//! recursion and `vocabulary` decides which obligations it walks into. `identity` and
//! `machinery` answer what the walk alone asks of the compiler. The readers that others ask too are
//! in the [query layer](crate::resolve::query).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/walk.md`.

mod fact_wiring;
mod identity;
mod leaves;
mod machinery;
mod vocabulary;

pub use identity::*;
pub use leaves::*;
pub use machinery::*;
pub use vocabulary::*;
