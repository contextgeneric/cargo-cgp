//! An impl of a `#[cgp_auto_dispatch]` trait whose own `where` clause names the macro's hidden
//! walk.
//!
//! The macro's blanket impl has bounds on the walk too. The tool knows that impl by the macro that
//! wrote it, so the `[CGP-E023]` names the program's impl. No program needs such a bound.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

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
