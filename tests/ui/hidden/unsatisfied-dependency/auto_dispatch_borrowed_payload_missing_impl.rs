//! A `#[cgp_auto_dispatch]` payload that is a reference to a type of the crate, without the trait.
//!
//! The variant `Square` holds a `&'static Square`, which does not implement `HasArea`. The tool
//! names the payload and its variant, and its `help` treats the payload as a foreign type. Its
//! `pub struct Square(pub &Square);` lacks a lifetime and takes the name of the struct that it
//! wraps. The `help` also says that an impl for `&Square` conflicts with the macro's blanket impl.
//! It does not: with `impl HasArea for &'static Square`, the program compiles.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
