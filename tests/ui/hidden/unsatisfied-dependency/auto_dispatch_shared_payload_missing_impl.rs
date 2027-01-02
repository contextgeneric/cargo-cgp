//! A `#[cgp_auto_dispatch]` enum two of whose variants hold one payload type, which lacks the
//! trait.
//!
//! The variants `Small` and `Large` both hold `Square`, which does not implement `HasArea`. The
//! tree reaches two `[CGP-E130]` causes, one behind each variant's step, and one help implements
//! `HasArea` for `Square`. The two causes name one payload, so the headline keeps the class
//! sentence with their count,
//! ``[CGP-E003] the trait `HasArea` is not implemented for `Shape`: 2 root causes``.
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
    Small(Square),
    Large(Square),
}
fn main() {
    let _ = Shape::Circle(Circle).area();
}
