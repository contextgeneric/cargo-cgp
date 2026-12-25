//! An impl of a `#[cgp_auto_dispatch]` trait whose own `where` clause names the macro's hidden
//! walk.
//!
//! The tool knows the macro's blanket impl by its bound on the walk. Here both impls have one, so
//! neither is known as the program's, and rustc's `E0119` stays. No program needs such a bound.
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

pub struct Circle;

impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}

impl<T> HasArea for Vec<T>
where
    for<'a> T: __CgpDispatchWalk__HasArea__area<'a, u8>,
{
    fn area(&self) -> f64 {
        0.0
    }
}

fn main() {}
