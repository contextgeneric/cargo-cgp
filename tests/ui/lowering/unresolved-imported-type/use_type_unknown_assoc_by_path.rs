//! Misspelled `#[use_type]` imports that name their traits by a path, where two modules declare a
//! `HasScalarType`.
//!
//! For `types::HasScalarType`, the notes of rustc's error point at the trait's `Scalar`, so the
//! tool names the rename in the import, with the trait as the program wrote it. Neither type of
//! `others::HasScalarType` is close to `Weight`, so rustc writes no note for it, and the tool adds
//! no help.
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

pub mod others {
    pub trait HasScalarType {
        type Scalar;
        type Unit;
    }
}

#[cgp_fn]
#[use_type(types::HasScalarType.Scalr)]
pub fn get_scalar(&self) -> Scalr {
    todo!()
}

#[cgp_fn]
#[use_type(others::HasScalarType.Weight)]
pub fn get_weight(&self) -> Weight {
    todo!()
}

fn main() {}
