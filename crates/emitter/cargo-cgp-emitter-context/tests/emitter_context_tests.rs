//! The unit tests of the emitter's contexts: the order of the text passes, the names that the
//! post-processing asks for, and the order of the stages.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_errors;
extern crate rustc_middle;
extern crate rustc_span;

pub mod emitter_context;
