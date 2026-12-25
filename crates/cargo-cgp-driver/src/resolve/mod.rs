//! Typed root-cause resolution for CGP check-trait failures, into the rustc-free
//! [`Resolved`](cargo_cgp_leaf::Resolved) the emitter words through
//! [`plan_resolved`](cargo_cgp_diagnosis_plan::PlanResolved::plan_resolved). See
//! `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/overview.md`.
//!
//! A resolver module imports only modules earlier in this order: `query`, `cache`, and `ctx`;
//! `data`; `label`; `classify`; `walk`; `anchors`, what an anchor reads; `call_site`; `anchor`;
//! `overflow`; and `anchor_list`, the ordered list of anchors [`resolve`] tries. The readers in
//! [`detect`](crate::detect) share the `query` layer.

pub mod anchor;
mod anchor_list;
mod anchors;
pub mod cache;
pub mod call_site;
pub mod classify;
mod ctx;
pub mod data;
pub mod label;
mod overflow;
pub mod query;
pub mod walk;

pub use anchor_list::{ANCHORS, AcceptDataCall, Anchor, resolve};
pub use anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, CanResolveAnchor,
};
pub use ctx::RustcCx;
pub use overflow::overflow_walk;
