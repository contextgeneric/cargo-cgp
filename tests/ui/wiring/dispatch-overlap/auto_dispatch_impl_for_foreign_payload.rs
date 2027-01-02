//! A `#[cgp_auto_dispatch]` trait implemented for a foreign payload type, `String`.
//!
//! `#[cgp_auto_dispatch]` implements `HasArea` for every type with `HasFields` and an extractor. An
//! impl for `String` conflicts with that blanket impl, since an upstream crate may add those traits
//! for `String`. The tool rewords rustc's `E0119` as `[CGP-E023]` and keeps its two carets. Its
//! note says that `String` may become an extensible type. Its help holds the string in a local
//! payload struct, or dispatches the enum with `#[derive_dispatch]`.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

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
