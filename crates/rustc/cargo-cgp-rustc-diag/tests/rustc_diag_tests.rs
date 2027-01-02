//! The unit tests of the edits of a diagnostic: the message and the spans of a reshape, the
//! suggestions that stay, and the post-processing of every message and label.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_errors;
extern crate rustc_span;

pub mod rustc_diag;
