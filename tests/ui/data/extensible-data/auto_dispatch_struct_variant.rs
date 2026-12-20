//! A `#[cgp_auto_dispatch]` enum with a struct-like variant, which `#[derive(CgpData)]` rejects.
//!
//! A variant holds one unnamed field or none, so the derive rejects
//! `Rect { width: f64, height: f64 }` with a message that names the variant and the fix, a payload
//! struct as `Rect(Rect)`. The failed derive leaves `Shape` without `HasFields`, so the call gets a
//! second error, `[CGP-E003]`, whose help says to derive the traits the failed derive would have
//! given.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E003 CGP-E104 CGP-E123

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
