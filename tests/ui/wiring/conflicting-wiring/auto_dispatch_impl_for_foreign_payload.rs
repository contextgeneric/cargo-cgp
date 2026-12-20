//! A `#[cgp_auto_dispatch]` trait implemented for a foreign payload type, `String`.
//!
//! `#[cgp_auto_dispatch]` implements `HasArea` for every type with `HasFields` and an extractor. An
//! impl for `String` conflicts with that blanket impl, since an upstream crate may add those traits
//! for `String`. rustc reports `E0119` with that upstream note, and the tool keeps it. Nothing says
//! to hold the string in a local payload type.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::prelude::*;

pub struct Circle;
pub struct Square;
impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}
impl HasArea for Square {
    fn area(&self) -> f64 {
        4.0
    }
}

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

impl HasArea for String {
    fn area(&self) -> f64 {
        self.len() as f64
    }
}
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Named(String),
}
fn main() {
    let _ = Shape::Circle(Circle).area();
}
