//! Impls of `#[cgp_auto_dispatch]` traits for an extensible enum named `Nil`, and for one with a
//! type parameter.
//!
//! The tool knows CGP's `Nil` by its definition, so the program's own `Nil` is an extensible type
//! like any other. The second `[CGP-E023]` writes `Shape` with the argument of the impl.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

pub struct Circle;

impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}

#[derive(CgpData)]
pub enum Nil {
    Circle(Circle),
}

impl HasArea for Nil {
    fn area(&self) -> f64 {
        0.0
    }
}

#[cgp_auto_dispatch]
pub trait HasScaled<Scale> {
    fn scaled(&self, scale: Scale) -> f64;
}

impl<Scale> HasScaled<Scale> for Circle {
    fn scaled(&self, _scale: Scale) -> f64 {
        3.0
    }
}

pub mod shapes {
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Shape<T> {
        Circle(super::Circle),
        Other(T),
    }
}

impl HasScaled<f64> for shapes::Shape<Circle> {
    fn scaled(&self, _scale: f64) -> f64 {
        0.0
    }
}

fn main() {}
