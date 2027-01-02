//! A generic function bounded on a `#[cgp_auto_dispatch]` trait, called with an enum one payload of
//! which lacks the trait.
//!
//! `total<T: HasArea>` takes `&[Shape]`, and `Square` does not implement `HasArea`. The bound-call
//! anchor types the argument `&[Shape::Circle(Circle)]` as `&[Shape; 1]`, which fills `total`'s
//! `&[T]`. The anchor therefore walks `Shape: HasArea`. The tool leads with
//! ``[CGP-E003] the payload `Square` of the variant `Square` does not implement `HasArea` ``,
//! through the dispatch of `area` to `Square`. Its help implements `HasArea` for `Square`.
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
#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}
fn total<T: HasArea>(items: &[T]) -> f64 {
    items.iter().map(HasArea::area).sum()
}
fn main() {
    let _ = total(&[Shape::Circle(Circle)]);
}
