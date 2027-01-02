//! A `#[cgp_fn]` body that calls an undeclared trait with a const parameter,
//! `TakeArray<const N: usize>`.
//!
//! The tool reports `[CGP-E030]` without a help, since it writes only type arguments and the bound
//! needs the constant.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030

use cgp::prelude::*;

#[cgp_fn]
pub fn take_array<const N: usize>(&self, #[implicit] scale: &u64, values: [u64; N]) -> u64 {
    values.iter().sum::<u64>() * scale
}

#[cgp_fn]
pub fn total(&self) -> u64 {
    self.take_array([1, 2, 3])
}

fn main() {}
