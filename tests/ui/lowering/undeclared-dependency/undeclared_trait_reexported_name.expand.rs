#![feature(prelude_import)]
//! A `#[cgp_fn]` body that calls an undeclared trait of another crate, which that crate makes
//! public under a new name alone.
//!
//! `cgp-test-component-library` declares `CanTally` in a private module and re-exports it as
//! `Tally`. The header writes the name of the declaration, and the help the public one, which
//! `#[uses]` can name.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_component_library::Tally;
///The trait for the `doubled` operation.
pub trait Doubled {
    ///The `doubled` operation.
    fn doubled(&self) -> u64;
}
impl<__Context__> Doubled for __Context__ {
    fn doubled(&self) -> u64 {
        self.tally() * 2
    }
}
fn main() {}
