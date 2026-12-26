//! A `#[cgp_auto_dispatch]` payload that is an enum without `#[derive(CgpData)]`.
//!
//! The macro implements `HasArea` for an enum with the derive alone, so `Group` lacks the trait
//! whatever its payloads have. The tool ends at the payload `Group`, and its `help` says to
//! implement `HasArea` for `Group`.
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
