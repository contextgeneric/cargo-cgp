//! The provider that words each cause, in a module for each domain of causes that has no crate of
//! its own under `crates/domain/`.
//!
//! A cause has one sentence and one code, wherever it appears: the headline of a block with this
//! one cause, the `root cause:` line, and the tree's last entry (see
//! `cgp-knowledge-base/cargo-cgp/error-code.md`). [`SharedWordings`](super::SharedWordings) wires
//! each provider to its cause.

mod bounds;
mod data;
mod dispatch;
mod errors;
mod fields;
mod providers;

pub use bounds::*;
pub use data::*;
pub use dispatch::*;
pub use errors::*;
pub use fields::*;
pub use providers::*;
