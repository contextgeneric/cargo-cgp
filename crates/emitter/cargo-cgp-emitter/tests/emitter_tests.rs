//! The unit tests of the emitter: the containment of a panic, the queue of the analysis, the order
//! of diagnostics, what the core keeps, the facts about the crate, the suggestions that it edits,
//! and the transform, the flush, and a pass over the buffer, over a context of the tests.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_data_structures;
extern crate rustc_errors;
extern crate rustc_lint_defs;
extern crate rustc_span;

pub mod emitter;
