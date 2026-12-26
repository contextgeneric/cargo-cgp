//! A `#[cgp_auto_dispatch]` payload that is a boxed trait object of the crate's own trait.
//!
//! The variant `Drawn` holds a `Box<dyn Draw>`, which does not implement `HasArea`. The crate
//! defines `Draw`, so an impl for the box does not conflict with the macro's blanket impl. The
//! `help` says to implement `HasArea` for `Box<dyn Draw>`. With that impl, the program compiles.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E130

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

pub trait Draw {}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Drawn(Box<dyn Draw>),
}

fn main() {
    let _ = Shape::Circle(Circle).area();
}
