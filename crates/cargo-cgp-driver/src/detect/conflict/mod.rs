//! Deciding which wiring conflict an `E0119` is about, over facts, and reading those facts from the
//! compiler.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-conflicts.md`.

mod conflict_decision;
mod conflict_facts;
mod conflict_relation;
mod readers;

pub use conflict_decision::*;
pub use conflict_facts::*;
pub use conflict_relation::*;
pub use readers::*;
