//! A generic function bounded on a `#[cgp_auto_dispatch]` trait, called with an enum one payload of
//! which lacks the trait.
//!
//! `total<T: HasArea>` takes `&[Shape]`, and `Square` does not implement `HasArea`. The tool's tree
//! follows the trait's blanket impl for `Square` rather than the walk, and blames `Square`'s
//! missing `HasFields` and `HasExtractorRef`, with a help to derive `HasFields` on the payload. The
//! cause, `Square: HasArea`, is absent from the output, and the help names a wrong fix.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md.

//@quality: hidden
//@codes: CGP-E003 CGP-E104 CGP-E123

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
