//! The unit tests of what an undeclared requirement asks of the compiler.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;

pub mod rustc_undeclared_requirements;
