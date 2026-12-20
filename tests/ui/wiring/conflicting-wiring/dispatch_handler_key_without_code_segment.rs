//! An enum input of a computer wired to `UseDispatch` by a key without the `Code` segment.
//!
//! A key has one segment per type parameter of its component, so `CanCompute<Code, Input>`'s entry
//! for the input `Shape` belongs at `@ComputerComponent.<Code> Code.Shape`. `App` writes
//! `@ComputerComponent.Shape`, which overlaps `@ComputerComponent.<Code> Code.Square` where `Code`
//! is `Shape`. rustc reports `E0119`, which the tool keeps without a code, and the check reports
//! the missing `@ComputerComponent.Area.Shape` with a near-miss help that names the short key,
//! while neither says that the key lacks its `Code` segment.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E103 CGP-E113

use core::marker::PhantomData;

use cgp::core::component::UseDispatch;
use cgp::extra::handler::{Computer, ComputerComponent};
use cgp::prelude::*;

pub struct Area;
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}
pub struct Circle(pub f64);
pub struct Square(pub f64);

#[cgp_new_provider]
impl<Context, Code> Computer<Context, Code, Square> for SquareArea {
    type Output = f64;
    fn compute(_c: &Context, _code: PhantomData<Code>, input: Square) -> f64 {
        input.0 * input.0
    }
}
#[cgp_new_provider]
impl<Context, Code> Computer<Context, Code, Circle> for CircleArea {
    type Output = f64;
    fn compute(_c: &Context, _code: PhantomData<Code>, input: Circle) -> f64 {
        3.0 * input.0 * input.0
    }
}

pub struct App;
delegate_components! {
    App {
        open ComputerComponent;
        @ComputerComponent.<Code> Code.Square: SquareArea,
        @ComputerComponent.<Code> Code.Circle: CircleArea,
        @ComputerComponent.Shape: UseDispatch,
    }
}
check_components! { App { ComputerComponent: (Area, Shape), } }
fn main() {}
