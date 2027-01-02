//! The codes of the two ways that a lookup never resolves. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E020`: resolving a component's wiring leads back to itself. Stamped on an `E0275` overflow
/// on a consumer trait, or on the `CanUseComponent` bound of a check entry, whose wiring walk meets
/// an obligation again.
pub const WIRING_CYCLE: &str = "CGP-E020";

/// `CGP-E021`: resolving a component's wiring grows without end, each step requiring a consumer
/// trait for a larger type. That trait can be another one than the component's own, below it.
/// Stamped on the same overflows as [`WIRING_CYCLE`], where the wiring walk meets ever larger
/// requirements without a repeat.
pub const GROWING_LOOKUP: &str = "CGP-E021";
