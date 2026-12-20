//! A generic function bounded on a `#[cgp_auto_dispatch]` trait, called with an enum without
//! `#[derive(CgpData)]`.
//!
//! The blanket impl needs the enum's `HasFields` and extractor, which `Shape` lacks without the
//! derive. Reached through `total<T: HasArea>`, rustc's `E0277` stays unrewritten: "the trait bound
//! `Shape: HasArea` is not satisfied". Its help says that the trait is implemented for `Circle`. No
//! line names the missing derive, which the method-call form's help names.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md.

//@quality: hidden
//@codes: none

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
pub enum Shape {
    Circle(Circle),
}
fn total<T: HasArea>(items: &[T]) -> f64 {
    items.iter().map(HasArea::area).sum()
}
fn main() {
    let _ = total(&[Shape::Circle(Circle)]);
}
