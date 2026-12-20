//! A handler key without the `Code` segment, beside an entry that keys every input under a
//! concrete `Code`.
//!
//! `App` writes `@ComputerComponent.Shape`, which lacks the segment for `CanCompute`'s `Code`
//! parameter, and also `@ComputerComponent.Draw.<Input> Input`. A generic key
//! `@ComputerComponent.<Code> Code.Shape` would overlap that second entry where `Code` is `Draw`,
//! so the help leaves it out. rustc reports `E0119` for the short key, and the tool reports the
//! second entry's overlap with the per-type entries as `[CGP-E011]`. The check reports the missing
//! `@ComputerComponent.Area.Shape`, with a near-miss help that names the short key.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E011 CGP-E101 CGP-E103 CGP-E113

use core::marker::PhantomData;

use cgp::core::component::UseDispatch;
use cgp::extra::handler::{Computer, ComputerComponent};
use cgp::prelude::*;

pub struct Area;
pub struct Draw;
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

#[cgp_new_provider]
impl<Context, Code, Input> Computer<Context, Code, Input> for DrawNothing {
    type Output = f64;
    fn compute(_c: &Context, _code: PhantomData<Code>, _input: Input) -> f64 {
        0.0
    }
}

pub struct App;
delegate_components! {
    App {
        open ComputerComponent;
        @ComputerComponent.<Code> Code.Square: SquareArea,
        @ComputerComponent.<Code> Code.Circle: CircleArea,
        @ComputerComponent.Shape: UseDispatch,
        @ComputerComponent.Draw.<Input> Input: DrawNothing,
    }
}
check_components! { App { ComputerComponent: (Area, Shape), } }
fn main() {}
