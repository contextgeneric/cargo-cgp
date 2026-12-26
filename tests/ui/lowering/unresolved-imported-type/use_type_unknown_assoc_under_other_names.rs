//! Misspelled `#[use_type]` imports from traits that the program knows by another name: from a glob
//! over a re-export, by the path of a re-export with an alias, and from a trait with two types
//! under a renamed import.
//!
//! Each `help` renames the type in the import. The alias `Number` keeps its uses.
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

    pub trait HasShape {
        type Outline;
        type Surface;
    }

    pub mod public {
        pub use super::HasScalarType as ScalarType;
    }
}

use types::HasShape as Shape;
use types::public::*;

#[cgp_fn]
#[use_type(ScalarType.Scalr)]
pub fn from_glob(&self) -> Scalr {
    todo!()
}

#[cgp_fn]
#[use_type(types::public::ScalarType.{Weight as Number})]
pub fn from_path(&self) -> Number {
    todo!()
}

#[cgp_fn]
#[use_type(Shape.Outlin)]
pub fn from_import(&self) -> Outlin {
    todo!()
}

fn main() {}
