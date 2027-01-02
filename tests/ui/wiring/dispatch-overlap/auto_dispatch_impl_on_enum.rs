//! A hand-written impl of a `#[cgp_auto_dispatch]` trait on the extensible enum itself.
//!
//! `#[cgp_auto_dispatch]` already implements `HasArea` for `Shape`, which derives `CgpData`. The
//! hand-written impl therefore conflicts with the macro's blanket impl. The tool rewords rustc's
//! `E0119` as `[CGP-E023]` and keeps its two carets. Its note says that the macro implements
//! `HasArea` for `Shape` by calling each variant's payload. Its help removes the impl, or uses
//! `#[derive_dispatch]` for an enum whose behavior differs from its payloads'.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

use cgp::prelude::*;

pub struct Circle;
pub struct Square;
impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}
impl HasArea for Square {
    fn area(&self) -> f64 {
        4.0
    }
}

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}
impl HasArea for Shape {
    fn area(&self) -> f64 {
        0.0
    }
}
fn main() {
    let _ = Shape::Circle(Circle).area();
}
