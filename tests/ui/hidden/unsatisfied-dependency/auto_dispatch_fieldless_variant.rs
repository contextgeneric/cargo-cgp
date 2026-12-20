//! A `#[cgp_auto_dispatch]` enum with a fieldless variant, its method called on a tuple variant.
//!
//! The blanket impl requires every variant's payload to implement `HasArea`. The payload of `Empty`
//! is `Nil`, which does not. The tree descends through the walk's step for `Empty` and leads with
//! ``[CGP-E003] the fieldless variant `Empty` has no payload that implements `HasArea` ``. Its help
//! gives the variant a payload struct, or dispatches the enum with `#[derive_dispatch]`. The help
//! also says that an impl for `Nil` conflicts with the macro's blanket impl.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E130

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
    let _ = Shape::Circle(Circle).area();
}
