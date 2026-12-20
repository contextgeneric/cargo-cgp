//! A `#[cgp_auto_dispatch]` enum whose variant holds a foreign type, `String`, which lacks the
//! trait.
//!
//! The blanket impl requires the payload `String` to implement `HasArea`. The tool leads with
//! ``[CGP-E003] the payload `String` of the variant `Named` does not implement `HasArea` ``,
//! through the dispatch of `area` to `Named`. An impl of `HasArea` for `String` would conflict with
//! the macro's blanket impl. The help therefore holds the string in a payload struct,
//! `Named(Named)`, and implements `HasArea` for it.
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
    Named(String),
}
fn main() {
    let _ = Shape::Circle(Circle).area();
}
