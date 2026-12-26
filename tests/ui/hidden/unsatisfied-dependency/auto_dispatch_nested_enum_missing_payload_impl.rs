//! A `#[cgp_auto_dispatch]` payload that is a dispatched enum itself, one of whose payloads lacks
//! the trait.
//!
//! `Shape` holds the enum `Group`, whose variant `Square` holds a `Square` without `HasArea`. The
//! macro implements `HasArea` for `Group` once `Square` has it. The tool goes on from `Group` to
//! the dispatch over its own variants, and names the payload `Square`.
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
pub enum Group {
    Circle(Circle),
    Square(Square),
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Group(Group),
}

fn main() {
    let _ = Shape::Circle(Circle).area();
}
