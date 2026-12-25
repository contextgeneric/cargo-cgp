//! A misspelled `#[use_type]` import from a trait that the program imports under another name,
//! `HasScalarType as HasNumber`.
//!
//! rustc's message names `HasNumber`. The tool looks for a trait of that name and finds none, so it
//! leaves rustc's help, which respells the use and leaves the import wrong.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
