//! A `#[cgp_auto_dispatch]` payload that is a reference to a type of the crate, without the trait.
//!
//! The variant `Square` holds a `&'static Square`, which does not implement `HasArea`. A reference
//! to a type of the crate counts as the crate's own for Rust's orphan rule, so an impl for it does
//! not conflict with the macro's blanket impl. The `help` therefore says to implement `HasArea` for
//! `&Square`. With `impl HasArea for &Square`, the program compiles.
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

pub struct Square;

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(&'static Square),
}

fn main() {
    let _ = Shape::Circle(Circle).area();
}
