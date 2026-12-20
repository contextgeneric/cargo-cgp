//! A `#[cgp_auto_dispatch]` trait implemented for `Nil`, the payload of an enum's fieldless
//! variant.
//!
//! `#[cgp_auto_dispatch]` implements `HasArea` for every type with `HasFields` and an extractor. An
//! impl for `Nil` conflicts with that blanket impl, since an upstream crate may add those traits
//! for `Nil`. rustc reports `E0119` with that upstream note, and the tool keeps it. Nothing says to
//! give the variant a payload struct of its own or to dispatch the enum with `#[derive_dispatch]`.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::core::field::types::Nil;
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

impl HasArea for Nil {
    fn area(&self) -> f64 {
        0.0
    }
}
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
    Empty,
}
fn main() {
    let _ = Shape::Empty.area();
}
