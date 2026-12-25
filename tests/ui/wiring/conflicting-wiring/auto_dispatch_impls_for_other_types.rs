//! Impls of `#[cgp_auto_dispatch]` traits for a number, a tuple, a reference, and a type parameter.
//!
//! Each one overlaps the macro's blanket impl. The tool words such an overlap for a struct, an
//! enum, or a union alone, so it keeps rustc's `E0119`, which names neither the macro nor a fix.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

impl HasArea for f64 {
    fn area(&self) -> f64 {
        0.0
    }
}

#[cgp_auto_dispatch]
pub trait HasSize {
    fn size(&self) -> f64;
}

impl HasSize for (f64, f64) {
    fn size(&self) -> f64 {
        0.0
    }
}

#[cgp_auto_dispatch]
pub trait HasWeight {
    fn weight(&self) -> f64;
}

impl HasWeight for &'static str {
    fn weight(&self) -> f64 {
        0.0
    }
}

pub trait Flat {}

#[cgp_auto_dispatch]
pub trait HasDepth {
    fn depth(&self) -> f64;
}

impl<T: Flat> HasDepth for T {
    fn depth(&self) -> f64 {
        0.0
    }
}

fn main() {}
