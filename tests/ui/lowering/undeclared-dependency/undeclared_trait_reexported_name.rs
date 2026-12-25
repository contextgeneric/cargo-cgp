//! A `#[cgp_fn]` body that calls an undeclared trait of another crate, which that crate makes
//! public under a new name alone.
//!
//! `cgp-test-component-library` declares `CanTally` in a private module and re-exports it as
//! `Tally`. The header writes the name of the declaration, and the help the public one, which
//! `#[uses]` can name.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
use cgp_test_component_library::Tally;

#[cgp_fn]
pub fn doubled(&self) -> u64 {
    self.tally() * 2
}

fn main() {}
