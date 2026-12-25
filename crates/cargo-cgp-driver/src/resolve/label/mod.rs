//! Rendering a dependency path's predicates as human-readable tree labels.
//!
//! This is where every CGP wiring trait is replaced by the concept it stands for, so the reader
//! never meets a raw `IsProviderFor` or `Symbol`. `predicate_label` picks the
//! [`DepNode`](cargo_cgp_cause::DepNode) that a predicate reads as, and
//! [`render_ty`](cargo_cgp_rustc_render::render_ty) renders each type it names, resugaring CGP's
//! type-level spines back to their surface macros. The nodes are the steps of a cause's chain,
//! which [`cargo_cgp_graph`] draws as `cargo tree`-style text.

mod predicate_label;

pub use predicate_label::*;
