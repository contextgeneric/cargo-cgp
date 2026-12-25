//! Recovering the starting obligation of a check failure: each anchor reads one failure shape and
//! feeds the same walk, with five more in
//! [`call_site`](crate::resolve::call_site).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md`.

mod context_candidates;
mod use_site;
mod use_site_consumer;

pub use context_candidates::*;
pub use use_site::*;
pub use use_site_consumer::*;
