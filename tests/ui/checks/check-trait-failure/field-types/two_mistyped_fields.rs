//! A provider that reads two fields of another type.
//!
//! `RectangleArea` reads `height` and `width` as an `f64`, which `Rectangle` declares as an `i32`
//! and a `u8`. The tool takes one associated type of another type from each impl, so it reports
//! `height` alone. The mistake on `width` shows once `height` is right.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E004 CGP-E101 CGP-E102 CGP-E112

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] height: f64, #[implicit] width: f64) -> f64 {
        width * height
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub height: i32,
    pub width: u8,
}

delegate_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
    }
}

check_components! {
    Rectangle {
        AreaCalculatorComponent,
    }
}

fn main() {}
