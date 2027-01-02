//! The unit tests of the reading of a type without type checking.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_hir;
extern crate rustc_infer;
extern crate rustc_middle;

pub mod rustc_exprs;
