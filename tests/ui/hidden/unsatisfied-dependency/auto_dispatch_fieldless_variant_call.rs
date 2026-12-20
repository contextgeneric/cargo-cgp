//! A `#[cgp_auto_dispatch]` method called on an enum's fieldless variant.
//!
//! `Shape::Empty` has no fields, so its payload is `Nil`, which does not implement `HasArea`. The
//! generated blanket impl requires every variant's payload to implement the trait. So
//! `Shape::Empty.area()` fails with rustc's `E0599`, whose note names `Nil: HasArea`. The note
//! points at `Nil` in `cgp`'s own crates. The tool keeps the output unrewritten and names neither
//! the variant nor a fix.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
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
    Empty,
}
fn main() {
    let _ = Shape::Empty.area();
}
