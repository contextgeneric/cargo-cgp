//! What the decisions on the classes of mistakes ask of the compiler: the providers of the facts
//! that the rustc-free crate of each class states, and the few readers that the emitter calls
//! itself.
//!
//! These modules import the crates of readers under `crates/rustc/` and one another, never the
//! resolver. See
//! `cgp-knowledge-base/cargo-cgp/implementation/reshapes/README.md`.

mod body_mistake;
mod definition;
mod undeclared;
mod wiring_name;

pub use body_mistake::*;
pub use definition::*;
pub use undeclared::*;
pub use wiring_name::*;
