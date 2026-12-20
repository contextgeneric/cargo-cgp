//! A hand-written impl of a `#[cgp_auto_dispatch]` trait on the enum, written before the trait.
//!
//! Concern: the detector could take the hand-written impl for the macro's blanket impl when it
//! meets that impl first, so the enum's impl would come first in source order here.
//! Handled: the detector tells the two impls apart by the dispatch walk that bounds only the
//! blanket impl, in either order. The tool rewords rustc's `E0119` as `[CGP-E023]`, naming the impl
//! for `Shape`, as `auto_dispatch_impl_on_enum` does.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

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

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

fn main() {
    let _ = Shape::Circle(Circle).area();
}
