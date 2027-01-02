//! Two impls of the program for a `#[cgp_auto_dispatch]` trait that conflict, one of which names
//! the macro's hidden walk in its `where` clause.
//!
//! The two are for `Wrap`, which is no extensible type, so the macro's blanket impl has no part in
//! the conflict. The tool knows that the program wrote both, and keeps rustc's error, which marks
//! the two.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: none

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
