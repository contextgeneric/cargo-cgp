//! The unit tests of what the tool asks of the compiler about the types of a module.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

pub mod rustc_module_types;
