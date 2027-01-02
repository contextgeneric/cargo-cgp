//! The unit tests of the flush: the blocks of the failures that share a cause, the errors that
//! rustc repeats, and the closing lines.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_errors;
extern crate rustc_span;

pub mod flush;
