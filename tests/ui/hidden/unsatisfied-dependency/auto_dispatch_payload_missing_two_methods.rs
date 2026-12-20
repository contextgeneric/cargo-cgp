//! A `#[cgp_auto_dispatch]` trait with two methods, which one of an enum's payloads lacks.
//!
//! `Square` does not implement `HasGeometry`, and the program calls both `area` and `perimeter` on
//! `Shape`. The tool reports the first call and leads with
//! ``[CGP-E003] the payload `Square` of the variant `Square` does not implement `HasGeometry` ``.
//! The tree reaches that one cause through the dispatch of each method to `Square`. The help names
//! the payload once.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E130

use cgp::prelude::*;
pub struct Circle;
pub struct Square;
impl HasGeometry for Circle {
    fn area(&self) -> f64 {
        3.0
    }
    fn perimeter(&self) -> f64 {
        6.0
    }
}
#[cgp_auto_dispatch]
pub trait HasGeometry {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}
fn main() {
    let shape = Shape::Circle(Circle);
    let _ = shape.area() + shape.perimeter();
}
