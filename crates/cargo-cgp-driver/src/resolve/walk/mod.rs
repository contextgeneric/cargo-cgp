//! Walking the wiring's dependency graph down to each terminal root cause: `leaves` drives the
//! recursion and `vocabulary` decides which obligations it walks into. `identity`, `machinery`, and
//! `unsettled` answer what the walk alone asks of the compiler, and `fact_wiring` wires these
//! answers. The other readers behind them are beside the functions that they call, in the
//! [query layer](crate::resolve::query), the [labels](crate::resolve::label), and `leaves`.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/walk.md`.

mod fact_wiring;
mod identity;
mod leaves;
mod machinery;
mod unsettled;
mod vocabulary;

pub use identity::*;
pub use leaves::*;
pub use machinery::*;
pub use unsettled::*;
pub use vocabulary::*;
