//! A `#[cgp_auto_dispatch]` trait of two methods implemented for `Nil`.
//!
//! Concern: the macro generates a dispatch walk for each method, and the detector takes exactly
//! two impls at the carets, so impls generated per method could break that count.
//! Handled: the walks' impls carry spans of their own, so the carets hold only the blanket impl and
//! the impl for `Nil`. The tool rewords rustc's `E0119` as `[CGP-E023]`, as for a trait of one
//! method.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

use cgp::core::field::types::Nil;
use cgp::prelude::*;

pub struct Circle;
impl HasShape for Circle {
    fn area(&self) -> f64 {
        3.0
    }
    fn sides(&self) -> u32 {
        0
    }
}

#[cgp_auto_dispatch]
pub trait HasShape {
    fn area(&self) -> f64;
    fn sides(&self) -> u32;
}

impl HasShape for Nil {
    fn area(&self) -> f64 {
        0.0
    }
    fn sides(&self) -> u32 {
        0
    }
}
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Empty,
}
fn main() {
    let _ = Shape::Empty.sides();
}
