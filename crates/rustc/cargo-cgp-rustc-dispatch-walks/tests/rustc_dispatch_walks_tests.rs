//! The unit tests of the readers of a dispatch walk.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

pub mod rustc_dispatch_walks;
