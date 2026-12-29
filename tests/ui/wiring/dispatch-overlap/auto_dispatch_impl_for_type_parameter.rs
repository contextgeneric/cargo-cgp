//! An impl of a `#[cgp_auto_dispatch]` trait for every type with a bound.
//!
//! An extensible type may meet `Flat` too, so the impl overlaps the macro's blanket impl. The tool
//! has no wording for an impl on a type parameter, and keeps rustc's `E0119`, which names neither
//! the macro nor a fix.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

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
