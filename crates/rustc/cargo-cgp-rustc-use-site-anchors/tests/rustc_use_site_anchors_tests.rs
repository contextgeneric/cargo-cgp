//! The unit tests of the anchors that read the items at an error's places.
//!
//! One test target per crate, with a module per subject, keeps the crate to a single test binary.

#![feature(rustc_private)]

extern crate rustc_errors;
extern crate rustc_middle;
extern crate rustc_span;

pub mod rustc_use_site_anchors;
