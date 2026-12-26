//! A misspelled `#[use_type]` import from a trait that the program imports under another name,
//! `HasScalarType as HasNumber`.
//!
//! The `help` renames the type in the import from `HasNumber`, the program's own name for the
//! trait.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

pub mod types {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }
}

use types::HasScalarType as HasNumber;

#[cgp_fn]
#[use_type(HasNumber.Scalr)]
pub fn get_scalar(&self) -> Scalr {
    todo!()
}

fn main() {}
