//! The unit tests of the emitter's contexts: the order of the text passes, and the names that the
//! post-processing asks for.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_errors;

pub mod emitter_context;
