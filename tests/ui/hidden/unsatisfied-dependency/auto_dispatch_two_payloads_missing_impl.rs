//! A `#[cgp_auto_dispatch]` trait that two of an enum's three payloads lack.
//!
//! The blanket impl requires every variant's payload to implement `HasArea`, and `Square` and
//! `Triangle` do not. The call fails with `E0599`. The tool leads with one headline,
//! ``[CGP-E003] the payloads `Square` and `Triangle` do not implement `HasArea` ``, over both root
//! causes, each behind the walk's step for its variant. One help implements `HasArea` for both.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E130

use cgp::prelude::*;
pub struct Circle;
pub struct Square;
pub struct Triangle;
impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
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
    Triangle(Triangle),
}
fn main() {
    let _ = Shape::Circle(Circle).area();
}
