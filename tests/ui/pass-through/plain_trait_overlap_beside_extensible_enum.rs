//! Two hand-written impls of a plain trait that overlap, beside an extensible enum.
//!
//! `HasArea` carries no CGP attribute. Its blanket impl over `HasFields` and its impl for `Shape`,
//! which derives `CgpData`, overlap. rustc reports `E0119` between the two impls. Neither impl is a
//! wiring entry or a macro's blanket impl, and the tool keeps rustc's output unchanged.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::core::field::traits::HasFields;
use cgp::prelude::*;

pub struct Circle {
    pub radius: f64,
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
}

pub trait HasArea {
    fn area(&self) -> f64;
}

impl<T: HasFields> HasArea for T {
    fn area(&self) -> f64 {
        0.0
    }
}

impl HasArea for Shape {
    fn area(&self) -> f64 {
        1.0
    }
}

fn main() {}
