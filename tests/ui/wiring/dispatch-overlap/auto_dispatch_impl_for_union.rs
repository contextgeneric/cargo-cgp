//! An impl of a `#[cgp_auto_dispatch]` trait for a union of another crate.
//!
//! The compiler lets another crate implement the extensible-data traits for a union as for a
//! struct, so the overlap is a `[CGP-E023]` with the help for a foreign type.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

impl HasArea for core::mem::MaybeUninit<f64> {
    fn area(&self) -> f64 {
        0.0
    }
}

fn main() {}
