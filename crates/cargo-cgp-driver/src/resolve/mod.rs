//! Typed root-cause resolution for CGP check-trait failures, into the rustc-free
//! [`Resolved`](cargo_cgp_leaf::Resolved) the emitter words through
//! [`plan_resolved`](cargo_cgp_diagnosis_plan::PlanResolved::plan_resolved). See
//! `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/overview.md`.
//!
//! A resolver module imports only modules earlier in this order: `cache` and `ctx`; `classify` and
//! `walk_wiring`; `anchors`, what an anchor is; `call_site`; `anchor`; `overflow`; and
//! `anchor_list`, the ordered list of the [`Anchors`]. Below all of them are the crates under
//! `crates/rustc/`, which import nothing of the driver, and which the readers in
//! [`detect`](crate::detect) share.

pub mod anchor;
mod anchor_list;
mod anchors;
pub mod cache;
pub mod call_site;
pub mod classify;
mod ctx;
mod overflow;
mod walk_wiring;

pub use anchor_list::Anchors;
pub use anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, CanResolveAnchor,
    CanResolveFailure, FailureResolver, FailureResolverComponent, GatedAnchors, HasAnchorRule,
    HasAnchorRules,
};
pub use ctx::RustcCx;
pub use overflow::{
    CanExplainOverflow, OverflowExplainer, OverflowExplainerComponent, WalkFromCaret,
};
