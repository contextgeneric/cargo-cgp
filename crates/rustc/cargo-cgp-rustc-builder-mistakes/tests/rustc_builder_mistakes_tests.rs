//! The unit tests of what a composite's steps ask of the compiler.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_middle;

pub mod rustc_builder_mistakes;
