//! A generic function bounded on a `#[cgp_auto_dispatch]` trait, called with an enum without
//! `#[derive(CgpData)]`.
//!
//! The blanket impl needs the enum's `HasFields` and extractor, which `Shape` lacks without the
//! derive. The bound-call anchor types the argument `&[Shape::Circle(Circle)]` as `&[Shape; 1]`,
//! which fills `total`'s `&[T]`. The anchor therefore walks `Shape: HasArea`. The block leads with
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
fn total<T: HasArea>(items: &[T]) -> f64 {
    items.iter().map(HasArea::area).sum()
}
fn main() {
    let _ = total(&[Shape::Circle(Circle)]);
}
