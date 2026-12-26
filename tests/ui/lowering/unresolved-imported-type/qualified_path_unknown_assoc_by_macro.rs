//! A `macro_rules!` macro that writes `<Self as HasScalarType>::Scalr` from the name in its call,
//! in a `#[cgp_fn]` and in a plain trait.
//!
//! The path is the program's own, and no `#[use_type]` before it names the type. So the tool leaves
//! both errors, and rustc's help, which respells the name in the call, is right.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

macro_rules! scalar_path {
    ($name:ident) => {
        <Self as HasScalarType>::$name
    };
}

#[cgp_fn]
#[uses(HasScalarType)]
pub fn get_scalar(&self) -> scalar_path!(Scalr) {
    todo!()
}

pub trait HasValue: HasScalarType {
    fn value(&self) -> scalar_path!(Scalr);
}

fn main() {}
