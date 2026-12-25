#![feature(prelude_import)]
//! `#[cgp_fn]` bodies that call undeclared blanket traits whose parameters have defaults.
//!
//! The help leaves out a last argument that equals its parameter's default. `describe_byte` calls
//! `Describe<T = u8>` with a `u8`, so its help names `Describe` alone, while `describe_flag` calls
//! it with a `bool`, which the help writes. `pair_flags` calls `Pair<A, B = A>` with two `bool`
//! values, and the default of `B` follows from `A`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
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
///The trait for the `describe_byte` operation.
pub trait DescribeByte {
    ///The `describe_byte` operation.
    fn describe_byte(&self);
}
impl<__Context__> DescribeByte for __Context__ {
    fn describe_byte(&self) {
        self.describe(1_u8);
    }
}
///The trait for the `describe_flag` operation.
pub trait DescribeFlag {
    ///The `describe_flag` operation.
    fn describe_flag(&self);
}
impl<__Context__> DescribeFlag for __Context__ {
    fn describe_flag(&self) {
        self.describe(true);
    }
}
///The trait for the `pair_flags` operation.
pub trait PairFlags {
    ///The `pair_flags` operation.
    fn pair_flags(&self);
}
impl<__Context__> PairFlags for __Context__ {
    fn pair_flags(&self) {
        self.pair(true, false);
    }
}
fn main() {}
