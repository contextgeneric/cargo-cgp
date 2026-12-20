//! A generic function bounded on a `#[cgp_auto_dispatch]` trait, called with an enum that has a
//! fieldless variant.
//!
//! The payload of `Empty` is `Nil`, which does not implement `HasArea`. Reached through
//! `total<T: HasArea>`, the tool prints the tree through the walk's step for `Empty`. The tree sits
//! under rustc's own headline, ``the trait bound `Product![]: HasArea` is not satisfied``, without
//! a code in the headline or a `root cause:` note.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E104 CGP-E105 CGP-E117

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
