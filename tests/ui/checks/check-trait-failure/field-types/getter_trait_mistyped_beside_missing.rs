//! A getter trait of two fields, one of another type and one that the context lacks.
//!
//! `HasSize` reads `height` and `width` as an `f64`. `Rectangle` declares `height` as an `i32` and
//! no `width`. The tool lists both as root causes, below the one step of `HasSize`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E004 CGP-E101 CGP-E102 CGP-E104 CGP-E110 CGP-E112

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasSize {
    fn height(&self) -> &f64;

    fn width(&self) -> &f64;
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
#[uses(HasSize)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        self.height() * self.width()
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub height: i32,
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
