//! A `#[cgp_fn]` that calls an undeclared generic trait twice on one line, with arguments of
//! different types, beside an error that is not about CGP.
//!
//! The two calls need `CanPair<u8>` and `CanPair<bool>`. The tool merges two errors with one
//! headline on one line, without a look at their helps, so the second import does not show.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E030

use cgp::prelude::*;

#[cgp_component(Pairer)]
pub trait CanPair<A> {
    fn pair(&self, first: A) -> u32;
}

#[cgp_fn]
pub fn pair_both(&self) -> u32 {
    self.pair(1_u8) + self.pair(true)
}

#[cgp_fn]
pub fn pair_twice(&self) -> u32 {
    self.pair(1_u8) + self.pair(2_u8)
}

#[cgp_fn]
pub fn pair_text(&self) -> u32 {
    String::new().pair(1_u8)
}

fn main() {}
