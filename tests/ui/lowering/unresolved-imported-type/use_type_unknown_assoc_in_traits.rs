//! A misspelled `#[use_type]` import on a component and on a getter trait.
//!
//! The component's method uses the name twice, and rustc reports each place once, although
//! `#[cgp_component]` copies the method into two traits. The tool replaces the help of each report
//! with the rename in the import.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_component(Scaler)]
#[use_type(HasScalarType.Scalr)]
pub trait CanScale {
    fn scale(&self, value: Scalr) -> Scalr;
}

#[cgp_auto_getter]
#[use_type(HasScalarType.Scalr)]
pub trait HasScale {
    fn scale(&self) -> &Scalr;
}

fn main() {}
