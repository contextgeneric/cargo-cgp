//! A misspelled `#[use_type]` import whose name is used in a provider's associated type and in its
//! method.
//!
//! The tool looks for the use inside a method alone. There it names the rename in the import. In
//! the associated type it leaves rustc's help, which respells the use and leaves the import wrong.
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

#[cgp_component(Maker)]
pub trait CanMake {
    type Output;

    fn make(&self) -> Option<Self::Output>;
}

#[cgp_impl(new MakeScalar)]
#[use_type(HasScalarType.Scalr)]
impl Maker {
    type Output = Scalr;

    fn make(&self) -> Option<Self::Output> {
        let value: Option<Scalr> = None;
        value
    }
}

fn main() {}
