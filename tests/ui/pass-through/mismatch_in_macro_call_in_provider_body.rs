//! The body of a `#[cgp_impl]` passes a call on `self` to `vec!`, where another type belongs. The
//! `E0308` must be on the `self` of the call, and must not reach from the attribute to it. The
//! macro rebuilds the tokens of a macro's call, so each group of them has to keep its own place.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::prelude::*;

pub trait HasName {
    fn name(&self, size: usize) -> String;
}

#[cgp_component(SizeLister)]
pub trait CanListSizes {
    fn sizes(&self) -> Vec<u8>;
}

#[cgp_impl(new ListOne)]
#[uses(HasName)]
impl SizeLister {
    fn sizes(&self) -> Vec<u8> {
        vec![self.name(1)]
    }
}

fn main() {}
