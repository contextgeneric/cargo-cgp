//! A `#[cgp_fn]` body that calls an undeclared trait of another crate, which that crate makes
//! public under two names.
//!
//! The program imports the trait as `counts::CanCount`, the name of its declaration. The root of
//! `cgp-test-component-library` re-exports it as `Count`. The help writes `Count`, the name on the
//! shorter path, which this module does not have in scope.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E030
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
use cgp_test_component_library::counts::CanCount;

#[cgp_fn]
pub fn doubled(&self) -> u64 {
    self.count_all() * 2
}

fn main() {}
