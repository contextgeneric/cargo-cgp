//! A generic function bounded on a `#[cgp_auto_dispatch]` trait whose associated type one payload
//! gives differently.
//!
//! Dispatch takes `Unit` from the first variant, `Circle`'s `&'static str`, and `Square` gives
//! `u32`. The call through `units<T: HasUnit>` fails with an `E0271`. The bound-call anchor reads
//! it and leads with
//! ``[CGP-E005] associated type `Unit` of `HasUnit` on `Square` is `u32`, but `&str` is required``.
//! Its tree is the method-call form's, through the dispatch of `unit` to the variant `Square`. Its
//! help says that dispatch takes `Unit` from the first variant, so `Square`'s impl must give
//! `&str`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E104 CGP-E105 CGP-E116

use cgp::prelude::*;
pub struct Circle;
pub struct Square;
#[cgp_auto_dispatch]
pub trait HasUnit {
    type Unit;
    fn unit(&self) -> Self::Unit;
}
impl HasUnit for Circle {
    type Unit = &'static str;
    fn unit(&self) -> &'static str {
        "cm"
    }
}
impl HasUnit for Square {
    type Unit = u32;
    fn unit(&self) -> u32 {
        1
    }
}
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}
fn units<T: HasUnit>(items: &[T]) -> usize {
    items.iter().map(HasUnit::unit).count()
}
fn main() {
    let _ = units(&[Shape::Circle(Circle)]);
}
