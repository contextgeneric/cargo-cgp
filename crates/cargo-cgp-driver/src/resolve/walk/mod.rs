//! Walking the wiring's dependency graph down to each terminal root cause.
//!
//! `cargo-cgp-walk` has the recursion, over the facts that its context answers. Here, `entry`
//! starts it at an obligation and folds what it finds into a `Resolved`. `identity`, `machinery`,
//! `open_lookup`, and `unsettled` answer what the walk alone asks of the compiler, and
//! `fact_wiring` wires these answers. The other readers behind them are beside the functions that
//! they call, in the [query layer](crate::resolve::query) and the
//! [labels](crate::resolve::label).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/walk.md`.

mod entry;
mod fact_wiring;
mod identity;
mod machinery;
mod open_lookup;
mod unsettled;

pub use entry::*;
pub use identity::*;
pub use machinery::*;
pub use open_lookup::*;
pub use unsettled::*;
