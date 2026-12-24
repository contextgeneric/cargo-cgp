//! The unit tests of the driver: rustc argument preparation, the expand marker flags, the help and
//! version answers, the panic containment, the emitter's stage list and its apply step, the
//! overflow drop for an unresolved wiring value, the text rewrite of a declined diagnostic, the
//! transform and the flush, the calls that the session's emitter forwards, each output format of a
//! direct run, the post-processing of span labels, the merge of a diagnostic rustc reports twice,
//! the flush's coalescing, the rebuilt explanation footer, the anchor list's gates, and the facts
//! that the compiler's context reads.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

// Linking `cargo-cgp-driver` links the compiler's `rustc_driver` dylib, which a crate may do only
// with the same `rustc_private` gate the driver binary carries.
#![feature(rustc_private)]

extern crate rustc_data_structures;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_lint_defs;
extern crate rustc_middle;
extern crate rustc_span;

pub mod driver;
