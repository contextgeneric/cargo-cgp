//! A generic function bounded on a `#[cgp_auto_dispatch]` trait, called with a `ref` binding of an
//! enum without `#[derive(CgpData)]`.
//!
//! The blanket impl needs the enum's `HasFields` and extractor, which `Shape` lacks without the
//! derive. `let ref shape = …` binds `shape` as `&Shape`, which fills `area_of`'s `item: &T`. The
//! bound-call anchor therefore walks `Shape: HasArea`. The block leads with
//! ``[CGP-E003] `Shape` does not implement `HasFields` and `HasExtractorRef` ``. Its help says to
//! derive `HasFields` and `ExtractField` on `Shape`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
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
pub enum Shape {
    Circle(Circle),
}
fn area_of<T: HasArea>(item: &T) -> f64 {
    item.area()
}
fn main() {
    let ref shape = Shape::Circle(Circle);
    let _ = area_of(shape);
}
