//! The unit tests of the resolver's step: which diagnostics are searched for a root cause, the
//! failures that restate a reported mistake, what an overflow becomes, and the text rewrite of a
//! diagnostic that could not be traced.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_errors;
extern crate rustc_span;

pub mod rustc_resolver;
