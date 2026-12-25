//! Recovering the starting obligation of a check failure: each anchor reads one failure shape and
//! feeds the same [walk](crate::resolve::walk), with five more in
//! [`call_site`](crate::resolve::call_site).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md`.

mod check_failure;
mod context_candidates;
mod enclosing_impls;
mod forward_entry;
mod impl_site;
mod provider_check;
mod seed;
mod use_site;
mod use_site_consumer;
mod wrapper_chain;

pub use check_failure::*;
pub use context_candidates::*;
pub use enclosing_impls::*;
pub use forward_entry::*;
pub use impl_site::*;
pub use provider_check::*;
pub use seed::*;
pub use use_site::*;
pub use use_site_consumer::*;
pub use wrapper_chain::*;
