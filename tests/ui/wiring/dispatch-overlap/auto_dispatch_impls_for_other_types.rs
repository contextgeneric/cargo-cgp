//! Impls of `#[cgp_auto_dispatch]` traits for a number, a tuple, and two references.
//!
//! No crate defines these types, so any other crate may make one an extensible type, and each impl
//! overlaps the macro's blanket impl. The `[CGP-E023]` says so, and its help holds the type in a
//! payload struct, as for a type of another crate.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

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

#[cgp_auto_dispatch]
pub trait HasDepth {
    fn depth(&self) -> f64;
}

impl<T> HasDepth for &T {
    fn depth(&self) -> f64 {
        0.0
    }
}

fn main() {}
