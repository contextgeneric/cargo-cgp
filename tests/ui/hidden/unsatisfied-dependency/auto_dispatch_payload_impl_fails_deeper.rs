//! A `#[cgp_auto_dispatch]` payload whose own impl of the trait needs a bound its argument lacks.
//!
//! `Labelled<T>` implements `HasArea` only when `T: Display`, and the variant holds
//! `Labelled<Opaque>`. rustc's notes name the unmet `Opaque: Display`. The tool leads with
//! ``[CGP-E003] the trait bound `Labelled<Opaque>: HasArea` is not satisfied`` and stops there,
//! since the walk does not descend a payload's own impl. It loses rustc's cause, `Opaque: Display`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md.

//@quality: hidden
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
