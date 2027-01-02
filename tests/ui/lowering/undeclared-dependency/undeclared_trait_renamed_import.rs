//! A `#[cgp_fn]` body that calls an undeclared trait imported under another name,
//! `GetCount as Counted`.
//!
//! The module has only `Counted` in scope, so the tool writes the trait by that name in the header
//! and the help, and `#[uses(Counted)]` compiles there.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030

use cgp::prelude::*;

pub mod types {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn get_count(&self, #[implicit] count: &u64) -> u64 {
        *count
    }
}

use types::GetCount as Counted;

#[cgp_fn]
pub fn doubled(&self) -> u64 {
    self.get_count() * 2
}

fn main() {}
