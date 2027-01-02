//! A generic function bounded on a `#[cgp_auto_dispatch]` trait, called with an enum that has a
//! fieldless variant.
//!
//! The payload of `Empty` is `Nil`, which does not implement `HasArea`. Reached through
//! `total<T: HasArea>`, the tool leads with
//! ``[CGP-E003] the fieldless variant `Empty` has no payload that implements `HasArea` ``, as the
//! method-call form does. The tree goes through the walk's step for `Empty`. The help gives the
//! variant a payload struct, or dispatches the enum with `#[derive_dispatch]`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E130

use cgp::prelude::*;
pub struct Circle;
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
    Empty,
}
fn total<T: HasArea>(items: &[T]) -> f64 {
    items.iter().map(HasArea::area).sum()
}
fn main() {
    let _ = total(&[Shape::Circle(Circle)]);
}
