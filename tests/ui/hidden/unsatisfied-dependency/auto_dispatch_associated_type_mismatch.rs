//! A `#[cgp_auto_dispatch]` trait whose payloads give its associated type different types.
//!
//! The blanket impl takes `Unit` from the first variant, `Circle`, whose `Unit` is `&'static str`,
//! and the walk requires every other payload to give the same type. `Square` gives `u32`, so
//! calling the method on the enum fails with `E0599` at the call. The tool's tree ends at the
//! walk's step for `Square`, `` `Enum! { Square(Square) }: __CgpDispatchWalk__HasUnit__unit<…>` ``,
//! and names neither payload's `Unit`.
//!
//! Error class: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md, with the headline under
//! https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/error_codes/e0599.md.
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: CGP-E003 CGP-E104 CGP-E117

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
