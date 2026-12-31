//! An impl beside the blanket impl of `#[cgp_auto_dispatch]`, under the macro's renamed import.
//!
//! The tool knows the blanket impl by the bounds that the macro writes and not by the macro's name,
//! so the overlap is a `[CGP-E023]`.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

use cgp::prelude::cgp_auto_dispatch as dispatch;

#[dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

pub struct Circle;

impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}

impl HasArea for String {
    fn area(&self) -> f64 {
        0.0
    }
}

fn main() {}
