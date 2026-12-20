//! A `#[cgp_auto_dispatch]` method called on an enum's fieldless variant.
//!
//! `Shape::Empty` has no fields, so its payload is `Nil`, which does not implement `HasArea`. The
//! generated blanket impl requires every variant's payload to implement the trait. The call-site
//! anchor types the unit variant `Shape::Empty` as `Shape` and walks `Shape: HasArea`. The block
//! leads with ``[CGP-E003] the trait bound `Product![]: HasArea` is not satisfied ``, through the
//! dispatch of `area` to `Empty`. It writes the payload as `Product![]` and names no fix.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E117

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
    Empty,
}
fn main() {
    let _ = Shape::Empty.area();
}
