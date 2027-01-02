//! The unit tests of the compiler's context: the rules of the anchors in their list, the cause that
//! each kind of requirement gets, the order of the cases, and the walk with its guards.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_errors;
extern crate rustc_middle;
extern crate rustc_span;

pub mod rustc_context;
