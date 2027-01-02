//! A computer's enum input wired to `UseDispatch` while its first variant's payload has no entry.
//!
//! `CanCompute` carries `#[derive_dispatch]`, so `@ComputerComponent.<Code> Code.Shape:
//! UseDispatch` sends each payload back through the context's wiring. `UseDispatch` takes the
//! associated `Output` from the first variant's provider, and the context wires `Square` but not
//! `Circle`. Both the `Output` helper and the walk's step for `Circle` reach the missing entry, so
//! the tree has two branches that end at
//! ``[CGP-E113] missing wiring for `@ComputerComponent.Area.Circle` on `App` ``.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E104 CGP-E105 CGP-E113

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

    fn compute(_context: &Context, _code: PhantomData<Code>, input: Square) -> f64 {
        input.0 * input.0
    }
}

pub struct App;

delegate_components! {
    App {
        open ComputerComponent;

        @ComputerComponent.<Code> Code.Square: SquareArea,
        @ComputerComponent.<Code> Code.Shape: UseDispatch,
    }
}

check_components! {
    App {
        ComputerComponent: (Area, Shape),
    }
}

fn main() {}
