//! A `macro_rules!` macro that writes `<Self as HasScalarType>::Scalr` from the name in its call,
//! in a `#[cgp_fn]` and in a plain trait.
//!
//! The path is the program's own, so rustc's help, which respells the name, is right in both. In
//! the `#[cgp_fn]`, the source before the name does not end in `::`, so the tool takes it for an
//! imported alias, and its help names an import that is not there. A plain trait takes no import,
//! so the tool leaves that error.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
