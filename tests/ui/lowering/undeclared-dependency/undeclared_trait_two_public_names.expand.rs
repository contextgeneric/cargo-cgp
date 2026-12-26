#![feature(prelude_import)]
//! A `#[cgp_fn]` body that calls an undeclared trait of another crate, which that crate makes
//! public under two names.
//!
//! The program imports the trait as `counts::CanCount`, the name of its declaration. The root of
//! `cgp-test-component-library` re-exports it as `Count`, on a shorter path. The help writes
//! `CanCount`, the name that this module has in scope.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_component_library::counts::CanCount;
///The trait for the `doubled` operation.
pub trait Doubled {
    ///The `doubled` operation.
    fn doubled(&self) -> u64;
}
impl<__Context__> Doubled for __Context__ {
    fn doubled(&self) -> u64 {
        self.count_all() * 2
    }
}
fn main() {}
