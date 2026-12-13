//! An open import of a `#[cgp_module]` type that mentions no abstract type. Such a type stays as
//! written, without an alias over the context, so the open import's pin passes the context to a
//! struct that takes no parameters (`E0107`). The fix is a plain import, since the type is already
//! concrete.
//!
//! CGP error class: none yet; a mistake in a `#[cgp_module]` type or an open import, outside the
//! catalog.

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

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
