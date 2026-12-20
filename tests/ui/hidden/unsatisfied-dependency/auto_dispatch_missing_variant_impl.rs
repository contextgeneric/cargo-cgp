//! A `#[cgp_auto_dispatch]` trait implemented for only one of an enum's two payload types.
//!
//! The generated blanket impl requires every variant's payload to implement the trait, so calling
//! the method on the enum fails with `E0599` at the call. rustc's notes name `Square: HasArea`
//! among the unsatisfied bounds, below a headline about the method's bounds on `Shape`.
//!
//! The call-site anchor reads the enum off the variant constructor. The tree descends through the
//! walk's step for `Square` to its requirement `Square: HasArea`, the cause. The walk stops there
//! rather than following the trait's blanket impl, which `Square` cannot use. The block leads with
//! ``[CGP-E003] the payload `Square` of the variant `Square` does not implement `HasArea` ``, which
//! the `[CGP-E130]` leaf states. Its help implements `HasArea` for `Square`.
//!
//! Error class: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md, with the headline under
//! https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/error_codes/e0599.md.

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E130

use cgp::prelude::*;

pub struct Circle;

pub struct Square;

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}

fn main() {
    let _ = Shape::Circle(Circle).area();
}
