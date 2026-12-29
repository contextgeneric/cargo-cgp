//! An enum wired to `UseDispatch` whose payload is a context that its provider needs a field from.
//!
//! Under receiver dispatch, each payload calls its own wiring of the component. `Square` wires
//! `AreaCalculatorComponent` to `RectangleArea`, whose implicit `height` argument `Square` lacks.
//! The tool's tree descends through the walk's step for `Square` and its wiring to
//! ``[CGP-E110] missing field `height` on `Square` ``, with a help to add the field.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E105 CGP-E110

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
#[derive_dispatch]
pub trait HasArea {
    fn area(#[dispatch] &self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

#[derive(HasField)]
pub struct Square {
    pub width: f64,
}

delegate_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
    }
}

delegate_components! {
    Square {
        AreaCalculatorComponent: RectangleArea,
    }
}

#[derive(CgpData)]
pub enum Shape {
    Rectangle(Rectangle),
    Square(Square),
}

delegate_components! {
    Shape {
        AreaCalculatorComponent: UseDispatch,
    }
}

check_components! {
    Shape {
        AreaCalculatorComponent,
    }
}

fn main() {}
