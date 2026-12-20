//! A hand-written impl of a `#[cgp_auto_dispatch]` trait on the extensible enum itself.
//!
//! `#[cgp_auto_dispatch]` already implements `HasArea` for `Shape`, which derives `CgpData`. The
//! hand-written impl therefore conflicts with the macro's blanket impl. rustc reports `E0119`
//! without a note, and the tool keeps it. Nothing says that the macro implements the trait for the
//! enum.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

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
