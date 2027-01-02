//! Providers that are not declared, wired for each shape of key but a single component.
//!
//! `Listed` wires one value for two components, and the tool reports it once, for the first.
//! `Areas`, the nested table of `App`, is keyed by types, which the message names as the program
//! wrote them. The entry of `Pathed` is keyed by an `@`-path, which the message names too. The call
//! of `App.area` overflows (`E0275`) only because `SquareArea` is not declared, so the tool drops
//! that error.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E043

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Farewell)]
pub trait CanLeave {
    fn leave(&self);
}

#[cgp_component(AreaCalculator)]
#[derive_delegate(UseDelegate<Shape>)]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

pub struct Square;

pub struct Listed;

delegate_components! {
    Listed {
        [GreeterComponent, FarewellComponent]: DoBoth,
    }
}

pub struct App;

delegate_components! {
    App {
        AreaCalculatorComponent: UseDelegate<new Areas {
            u32: IntegerArea,
            Square: SquareArea,
        }>,
    }
}

pub struct Pathed;

delegate_components! { Pathed { @app.greeter: GreetHi } }

fn main() {
    App.area(&Square);
}
