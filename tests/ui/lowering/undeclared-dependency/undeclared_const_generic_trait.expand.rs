#![feature(prelude_import)]
//! A `#[cgp_fn]` body that calls an undeclared trait with a const parameter,
//! `TakeArray<const N: usize>`.
//!
//! The tool reports `[CGP-E030]` without a help, since it writes only type arguments and the bound
//! needs the constant.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `take_array` operation.
pub trait TakeArray<const N: usize> {
    ///The `take_array` operation.
    fn take_array(&self, values: [u64; N]) -> u64;
}
impl<__Context__, const N: usize> TakeArray<N> for __Context__
where
    Self: HasField<Symbol!("scale"), Value = u64>,
{
    fn take_array(&self, values: [u64; N]) -> u64 {
        let scale: &u64 = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("scale")>,
        );
        values.iter().sum::<u64>() * scale
    }
}
///The trait for the `total` operation.
pub trait Total {
    ///The `total` operation.
    fn total(&self) -> u64;
}
impl<__Context__> Total for __Context__ {
    fn total(&self) -> u64 {
        self.take_array([1, 2, 3])
    }
}
fn main() {}
