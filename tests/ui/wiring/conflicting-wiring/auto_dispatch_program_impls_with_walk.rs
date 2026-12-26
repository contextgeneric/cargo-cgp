//! Two impls of the program for a `#[cgp_auto_dispatch]` trait that conflict, one of which names
//! the macro's hidden walk in its `where` clause.
//!
//! The two are for `Wrap`, which is no extensible type, so the macro's blanket impl has no part in
//! the conflict. The tool takes the impl with the walk for the macro's, and the `[CGP-E023]` blames
//! `#[cgp_auto_dispatch]`. No program needs such a bound.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E023

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

pub struct Wrap<T>(pub T);

impl<T> HasArea for Wrap<T>
where
    for<'a> T: __CgpDispatchWalk__HasArea__area<'a, u8>,
{
    fn area(&self) -> f64 {
        0.0
    }
}

impl<T> HasArea for Wrap<T> {
    fn area(&self) -> f64 {
        1.0
    }
}

fn main() {}
