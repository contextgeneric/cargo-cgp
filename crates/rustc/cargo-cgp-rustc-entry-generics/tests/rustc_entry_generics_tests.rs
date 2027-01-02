//! The unit tests of what an entry's generic parameters ask of the compiler.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

pub mod rustc_entry_generics;
