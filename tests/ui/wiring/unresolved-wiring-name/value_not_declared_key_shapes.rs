//! Providers that are not declared, wired for each shape of key but a single component.
//!
//! `Listed` wires one value for two components, and the tool reports it once, for the first.
//! `Areas`, the nested table of `App`, is keyed by types, which the message names as the program
//! wrote them. The entry of `Pathed` is keyed by an `@`-path, whose span is the whole macro call,
//! so the message quotes the call where the key belongs. An entry keyed by a type leaves no
//! requirement of a component to expect, so the call of `App.area` keeps rustc's overflow
//! (`E0275`).
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
