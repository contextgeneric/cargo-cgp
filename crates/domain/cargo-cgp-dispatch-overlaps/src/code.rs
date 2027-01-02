//! The codes of the impls that overlap a dispatched trait's blanket impl. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E023`: a hand-written impl of a `#[cgp_auto_dispatch]` trait overlaps the macro's blanket
/// impl, as an impl for `Nil`, for a foreign or built-in payload, or for the extensible enum itself
/// does.
/// Stamped on the `E0119` between the two impls.
pub const AUTO_DISPATCH_OVERLAP: &str = "CGP-E023";
