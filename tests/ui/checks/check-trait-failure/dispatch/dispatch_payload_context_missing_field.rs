//! An enum wired to `UseDispatch` whose payload is a context that its provider needs a field from.
//!
//! Under receiver dispatch, each payload calls its own wiring of the component. `Square` wires
//! `AreaCalculatorComponent` to `RectangleArea`, whose implicit `height` argument `Square` lacks.
//! rustc's `E0277` names the missing `height` read, but the tool's tree ends at the walk's step for
//! `Square`, `` `Enum! { Square(Square) }: __CgpDispatchWalk__AreaCalculator__area<…>` ``.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E117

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
