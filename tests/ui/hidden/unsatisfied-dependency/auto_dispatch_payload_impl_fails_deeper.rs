//! A `#[cgp_auto_dispatch]` payload whose own impl of the trait needs a bound its argument lacks.
//!
//! `Labelled<T>` implements `HasArea` only when `T: Display`, and the variant holds
//! `Labelled<Opaque>`. The headline names the unmet `Opaque: Display`, as rustc's notes do, and the
//! chain leads to it through the payload's own impl. No `help` asks to implement `HasArea` for the
//! payload, which has it.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E117

use cgp::prelude::*;
use core::fmt::Display;
pub struct Circle;
pub struct Opaque;
pub struct Labelled<T>(pub T);
impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}
impl<T: Display> HasArea for Labelled<T> {
    fn area(&self) -> f64 {
        self.0.to_string().len() as f64
    }
}
#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Labelled(Labelled<Opaque>),
}
fn main() {
    let _ = Shape::Circle(Circle).area();
}
