//! `#[cgp_fn]` functions that call an inner provider without `#[use_provider]`.
//!
//! The tool reports `[CGP-E031]` for both. The impl of a `#[cgp_fn]` has no provider trait to read
//! the context from, so the tool writes the import only for a component without parameters.
//! `doubled_shape_area` gets no help.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E031

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_component(ShapeAreaCalculator)]
pub trait CanCalculateShapeArea<Shape> {
    fn shape_area(&self, shape: &Shape) -> f64;
}

#[cgp_fn]
pub fn doubled_area<Inner>(&self) -> f64 {
    Inner::area(self) * 2.0
}

#[cgp_fn]
pub fn doubled_shape_area<Inner, Shape>(&self, shape: &Shape) -> f64 {
    Inner::shape_area(self, shape) * 2.0
}

fn main() {}
