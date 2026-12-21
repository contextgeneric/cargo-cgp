//! A `#[cgp_auto_dispatch]` trait whose payloads give its associated type different types.
//!
//! The blanket impl takes `Unit` from the first variant, `Circle`, whose `Unit` is `&'static str`,
//! and the walk requires every other payload to give the same type. `Square` gives `u32`, so
//! calling the method on the enum fails with `E0599` at the call. The tool's tree descends through
//! the walk's step for `Square` to ``[CGP-E116] associated type `Unit` of `HasUnit` on `Square` is
//! `u32`, but `&str` is required``. Its help says that dispatch takes `Unit` from the first
//! variant, so `Square`'s impl of `HasUnit` must give `&str`.
//!
//! Error class: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md, with the headline under
//! https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/error_codes/e0599.md.

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E116

use cgp::prelude::*;

#[derive(CgpVariant)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

pub struct Circle;

pub struct Square;

#[cgp_auto_dispatch]
pub trait HasUnit {
    type Unit;

    fn unit(&self) -> Self::Unit;
}

impl HasUnit for Circle {
    type Unit = &'static str;

    fn unit(&self) -> &'static str {
        "cm"
    }
}

impl HasUnit for Square {
    type Unit = u32;

    fn unit(&self) -> u32 {
        1
    }
}

fn main() {
    let _ = Shape::Circle(Circle).unit();
}
