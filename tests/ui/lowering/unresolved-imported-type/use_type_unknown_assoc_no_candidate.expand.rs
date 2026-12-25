#![feature(prelude_import)]
//! `#[use_type]` imports of `Weight` from a trait with two associated types of other names, and
//! from one without any.
//!
//! Nothing says which associated type is meant, so the tool adds no help. rustc's `E0576` names
//! neither the import nor the types that the trait declares.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasTypes {
    type Scalar;
    type Unit;
}
pub trait HasNothing {
    fn nothing(&self);
}
///The trait for the `get_weight` operation.
pub trait GetWeight: HasTypes {
    ///The `get_weight` operation.
    fn get_weight(&self) -> <Self as HasTypes>::Weight;
}
impl<__Context__> GetWeight for __Context__
where
    Self: HasTypes,
{
    fn get_weight(&self) -> <Self as HasTypes>::Weight {
        ::core::panicking::todo_default_msg()
    }
}
///The trait for the `get_nothing` operation.
pub trait GetNothing: HasNothing {
    ///The `get_nothing` operation.
    fn get_nothing(&self) -> <Self as HasNothing>::Weight;
}
impl<__Context__> GetNothing for __Context__
where
    Self: HasNothing,
{
    fn get_nothing(&self) -> <Self as HasNothing>::Weight {
        ::core::panicking::todo_default_msg()
    }
}
fn main() {}
