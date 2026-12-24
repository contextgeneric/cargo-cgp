//! Rendering a dependency path's predicates as human-readable tree labels.
//!
//! This is where every CGP wiring trait is replaced by the concept it stands for, so the reader
//! never meets a raw `IsProviderFor` or `Symbol`. `predicate_label` picks the
//! [`DepNode`](cargo_cgp_cause::DepNode) that a predicate reads as, and
//! [`render_ty`](fn@render_ty) renders each type it names, resugaring CGP's type-level spines back
//! to their surface macros. The nodes are the steps of a cause's chain, which [`cargo_cgp_graph`]
//! draws as `cargo tree`-style text.

mod empty_lists;
mod predicate_label;
mod render_ty;

pub use empty_lists::*;
pub use predicate_label::*;
pub use render_ty::*;
