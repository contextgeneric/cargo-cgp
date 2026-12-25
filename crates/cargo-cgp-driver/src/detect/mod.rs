//! What the decisions on a wiring name that does not resolve and on an undeclared requirement ask
//! of the compiler: the providers of the facts that the rustc-free crate of each class states, and
//! the few readers that the emitter calls itself. Those of the other classes are in crates under
//! `crates/rustc/`.
//!
//! These modules import the crates of readers under `crates/rustc/` and one another, never the
//! resolver. See
//! `cgp-knowledge-base/cargo-cgp/implementation/reshapes/README.md`.

mod definition;
mod wiring_name;

pub use definition::*;
pub use wiring_name::*;
