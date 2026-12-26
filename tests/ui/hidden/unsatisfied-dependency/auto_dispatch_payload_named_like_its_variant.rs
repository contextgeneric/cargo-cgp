//! `#[cgp_auto_dispatch]` payloads of foreign types that name their variants.
//!
//! The variant `String` holds a `String`, and `Line` a `Vec<Line>`. Neither payload implements
//! `HasArea`, and an impl for either conflicts with the macro's blanket impl. The `help` names each
//! payload struct after its variant, so `pub struct String(pub String);` holds itself and does not
//! compile.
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

pub struct Line;

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    String(String),
    Line(Vec<Line>),
}

fn main() {
    let _ = Shape::Circle(Circle).area();
}
