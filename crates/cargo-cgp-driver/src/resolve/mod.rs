//! Typed root-cause resolution for CGP check-trait failures, into the rustc-free
//! [`Resolved`](cargo_cgp_leaf::Resolved) the emitter words through
//! [`plan_resolved`](cargo_cgp_diagnosis_plan::PlanResolved::plan_resolved). See
//! `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/overview.md`.
//!
//! A resolver module imports only modules earlier in this order: `cache` and `ctx`; `classify`,
//! `walk_wiring`, and `class_wiring`; and `anchor_list`, the ordered list of the [`Anchors`]. Below
//! all of them are the crates under `crates/rustc/`, which import nothing of the driver, and the
//! readers in [`detect`](crate::detect), which `class_wiring` alone names.

mod anchor_list;
pub mod cache;
mod class_wiring;
pub mod classify;
mod ctx;
mod walk_wiring;

pub use anchor_list::Anchors;
pub use ctx::RustcCx;
