//! The codes of the mistakes in the body of a composite builder. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E072`: a `#[cgp_builder]` body calls a builder step too early, on the output of an earlier
/// step in its `#[use_builder]` chain, before that step runs. The Rust code stays `E0599`.
pub const COMPOSITE_STEP_OUT_OF_ORDER: &str = "CGP-E072";
