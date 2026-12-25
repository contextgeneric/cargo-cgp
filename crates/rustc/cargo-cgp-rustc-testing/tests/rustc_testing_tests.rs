//! The tests of the in-process compilation that the tests of other crates run on.

#![feature(rustc_private)]

extern crate rustc_data_structures;
extern crate rustc_hir;
extern crate rustc_middle;

pub mod rustc_testing;
