//! The unit tests of the walk's start and of what it alone asks of the compiler.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_data_structures;
extern crate rustc_middle;
extern crate rustc_span;

pub mod rustc_walk;
