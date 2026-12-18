//! An open import of a `#[cgp_module]` type that mentions no abstract type. Such a type stays as
//! written, without an alias over the context, so the open import's pin passes the context to a
//! struct that takes no parameters (`E0107`). The fix is a plain import, since the type is already
//! concrete.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_module]
pub mod markers {
    pub struct Marker {
        pub id: u8,
    }
}

#[cgp_fn]
#[use_type(Markers.{open Marker})]
pub fn new_marker(&self) -> Marker {
    Marker { id: 1 }
}

fn main() {}
