//! A misspelled `#[use_type]` import from a trait with a method that returns an `impl Trait`, and
//! one from an ordinary abstract type.
//!
//! The compiler gives `HasScalarType` a type without a name for the method's result. The tool asks
//! each type of the trait for its name, which panics. It contains the panic and leaves both errors
//! as rustc wrote them, whose help respells the use and leaves the import wrong.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

pub trait HasScalarType {
    type Scalar;

    fn scalars(&self) -> impl Iterator<Item = Self::Scalar>;
}

#[cgp_type]
pub trait HasUnitType {
    type Unit;
}

#[cgp_fn]
#[use_type(HasScalarType.Scalr)]
pub fn get_scalar(&self) -> Scalr {
    todo!()
}

#[cgp_fn]
#[use_type(HasUnitType.Unti)]
pub fn get_unit(&self) -> Unti {
    todo!()
}

fn main() {}
