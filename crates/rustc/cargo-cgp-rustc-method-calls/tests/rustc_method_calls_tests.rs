//! The unit tests of the search for a method call.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_span;

pub mod rustc_method_calls;
