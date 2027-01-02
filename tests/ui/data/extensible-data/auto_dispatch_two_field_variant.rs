//! A `#[cgp_auto_dispatch]` enum with a tuple variant of two fields, which `#[derive(CgpData)]`
//! rejects.
//!
//! A variant holds one unnamed field or none, so the derive rejects `Rect(f64, f64)`. Its message
//! names the variant, its two fields, and the fix, a payload struct. The failed derive leaves
//! `Shape` without `HasFields`, so the call fails too. The tool drops that second error, since it
//! only restates the derive's, and the derive's error shows alone, as rustc wrote it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;
pub struct Circle;
impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}
#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Rect(f64, f64),
}
fn main() {
    let _ = Shape::Circle(Circle).area();
}
