//! A generic function bounded on a `#[cgp_auto_dispatch]` trait whose associated type one payload
//! gives differently.
//!
//! Dispatch takes `Unit` from the first variant, `Circle`'s `&'static str`, and `Square` gives
//! `u32`. Reached through `units<T: HasUnit>`, the mismatch keeps rustc's `E0271` unrewritten:
//! "type mismatch resolving `<Square as HasUnit>::Unit == &str`". Its notes name the walk. The
//! method-call form of the same mistake gets the tool's tree.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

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
