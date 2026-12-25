//! A `#[cgp_auto_dispatch]` call on an enum without `#[derive(CgpData)]`.
//!
//! The blanket impl requires `HasFields` and `HasExtractorRef` of the enum, so rustc's `E0599` says
//! only that no method `area` is found for `Shape`. The tool resolves the call through the trait to
//! its two unmet requirements on the enum and states them as one: ``[CGP-E003] `Shape` does not
//! implement `HasFields` and `HasExtractorRef` ``, with a help naming
//! `#[derive(HasFields, ExtractField)]`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E123

use cgp::prelude::*;

pub struct Circle {
    pub radius: f64,
}

pub enum Shape {
    Circle(Circle),
}

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

impl HasArea for Circle {
    fn area(&self) -> f64 {
        self.radius
    }
}

fn main() {
    let _ = Shape::Circle(Circle { radius: 1.0 }).area();
}
