#![feature(prelude_import)]
//! An open import of a `#[cgp_module]` type that mentions no abstract type. Such a type stays as
//! written, without an alias over the context, so the open import's pin passes the context to a
//! struct that takes no parameters (`E0107`). The fix is a plain import, since the type is already
//! concrete.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
mod markers {
    pub struct Marker {
        pub id: u8,
    }
    ///The trait for the `markers` module.
    pub trait Markers {
        ///The `Marker` type.
        type Marker;
    }
    impl<__Context__> Markers for __Context__ {
        ///The `Marker` type.
        type Marker = Marker;
    }
}
pub use markers::*;
///The trait for the `new_marker` operation.
pub trait NewMarker: Markers {
    ///The `new_marker` operation.
    fn new_marker(&self) -> <Self as Markers>::Marker;
}
impl<__Context__> NewMarker for __Context__
where
    Self: Markers<Marker = Marker<Self>>,
{
    fn new_marker(&self) -> <Self as Markers>::Marker {
        Marker::<Self> { id: 1 }
    }
}
fn main() {}
