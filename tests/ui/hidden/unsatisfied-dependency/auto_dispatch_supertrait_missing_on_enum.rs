//! A `#[cgp_auto_dispatch]` trait with a supertrait that the enum does not implement.
//!
//! The macro bounds the enum by the trait's supertraits rather than dispatching them. So
//! `CanDescribe: HasName` needs `Shape: HasName`, which nothing implements. The tool leads with
//! ``[CGP-E003] the trait bound `Shape: HasName` is not satisfied``, through the trait's impl for
//! `Shape`. It does not say that the macro does not dispatch the supertrait.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E117

use cgp::prelude::*;
pub trait HasName {
    fn name(&self) -> String;
}
pub struct Circle;
impl HasName for Circle {
    fn name(&self) -> String {
        "circle".into()
    }
}
#[cgp_auto_dispatch]
pub trait CanDescribe: HasName {
    fn describe(&self) -> String;
}
impl CanDescribe for Circle {
    fn describe(&self) -> String {
        self.name()
    }
}
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
}
fn main() {
    let _ = Shape::Circle(Circle).describe();
}
