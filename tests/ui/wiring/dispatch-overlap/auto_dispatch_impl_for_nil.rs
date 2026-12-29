//! A `#[cgp_auto_dispatch]` trait implemented for `Nil`, the payload of an enum's fieldless
//! variant.
//!
//! `#[cgp_auto_dispatch]` implements `HasArea` for every type with `HasFields` and an extractor. An
//! impl for `Nil` conflicts with that blanket impl, since an upstream crate may add those traits
//! for `Nil`. The tool rewords rustc's `E0119` as `[CGP-E023]` and keeps its two carets. Its note
//! says that `Nil` may become an extensible type. Its help gives each fieldless variant a payload
//! struct, or dispatches the enum with `#[derive_dispatch]`.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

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
