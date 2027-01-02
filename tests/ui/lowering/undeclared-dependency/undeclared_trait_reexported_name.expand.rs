#![feature(prelude_import)]
//! `#[cgp_fn]` bodies that call an undeclared trait of another crate, which that crate makes public
//! under a new name alone.
//!
//! `cgp-test-component-library` declares `CanTally` in a private module and re-exports it as
//! `Tally`. The tool writes `Tally` where the module imports the trait by that name. In
//! `without_the_import`, the module has no name for the trait, so the message has the public one,
//! which the program can import. An attribute with that name needs the import, so no help writes
//! it.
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
pub mod without_the_import {
    use cgp::prelude::*;
    ///The trait for the `tripled` operation.
    pub trait Tripled {
        ///The `tripled` operation.
        fn tripled(&self) -> u64;
    }
    impl<__Context__> Tripled for __Context__ {
        fn tripled(&self) -> u64 {
            Self::tally(self) * 3
        }
    }
}
fn main() {}
