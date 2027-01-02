//! A `#[cgp_auto_dispatch]` enum with a struct-like variant, which `#[derive(CgpData)]` rejects.
//!
//! A variant holds one unnamed field or none, so the derive rejects
//! `Rect { width: f64, height: f64 }`. Its message names the variant and the fix, a payload struct
//! as `Rect(Rect)`. The failed derive leaves `Shape` without `HasFields`, so the call fails too.
//! The tool drops that second error, since it only restates the derive's, and the derive's error
//! shows alone, as rustc wrote it.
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
    Rect { width: f64, height: f64 },
}
fn main() {
    let _ = Shape::Circle(Circle).area();
}
