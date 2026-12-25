//! `#[cgp_fn]` bodies that call undeclared blanket traits whose parameters have defaults.
//!
//! The help leaves out a last argument that equals its parameter's default. `describe_byte` calls
//! `Describe<T = u8>` with a `u8`, so its help names `Describe` alone, while `describe_flag` calls
//! it with a `bool`, which the help writes. `pair_flags` calls `Pair<A, B = A>` with two `bool`
//! values, and the default of `B` follows from `A`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030

use cgp::core::field::traits::HasField;
use cgp::prelude::*;

pub trait Describe<T = u8> {
    fn describe(&self, value: T);
}

impl<Context, T> Describe<T> for Context
where
    Context: HasField<Symbol!("name")>,
{
    fn describe(&self, _value: T) {}
}

pub trait Pair<A, B = A> {
    fn pair(&self, first: A, second: B);
}

impl<Context, A, B> Pair<A, B> for Context
where
    Context: HasField<Symbol!("name")>,
{
    fn pair(&self, _first: A, _second: B) {}
}

#[cgp_fn]
pub fn describe_byte(&self) {
    self.describe(1_u8);
}

#[cgp_fn]
pub fn describe_flag(&self) {
    self.describe(true);
}

#[cgp_fn]
pub fn pair_flags(&self) {
    self.pair(true, false);
}

fn main() {}
