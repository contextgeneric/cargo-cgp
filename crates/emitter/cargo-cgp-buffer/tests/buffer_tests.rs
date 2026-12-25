//! The unit tests of settling the entries whose fate depends on another diagnostic.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_errors;
extern crate rustc_span;

pub mod buffer;
