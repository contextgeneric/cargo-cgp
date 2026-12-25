//! A `#[use_type]` import on a `#[cgp_module]` that misspells the associated type it imports.
//!
//! The attribute rewrites each bare `Scalr` in the module's functions, so rustc reports an `E0576`
//! at each one. The tool names the rename in the import for both.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_module(CanScale)]
#[use_type(HasScalarType.Scalr)]
pub mod scaling {
    use super::HasScalarType;

    pub fn unscaled(&self, value: Scalr) -> Scalr {
        value
    }
}

fn main() {}
