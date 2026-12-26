//! A `#[cgp_impl]` header that names the consumer trait, on a provider that reads a field of
//! another type and a field that the context lacks.
//!
//! The tool reads what the provider needs off the misused impl, as it does for any provider. It
//! reports the header as `[CGP-E032]`. A second error lists the missing `width` and the mistake on
//! `height`, an `i32` where an `f64` is read. Both remain once the header is right.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: acceptable
//@codes: CGP-E004 CGP-E032 CGP-E101 CGP-E102 CGP-E104 CGP-E110 CGP-E112

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl CanCalculateArea {
    fn area(&self, #[implicit] height: f64, #[implicit] width: f64) -> f64 {
        width * height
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
