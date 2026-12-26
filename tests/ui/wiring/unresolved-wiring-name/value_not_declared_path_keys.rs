//! Providers that are not declared, wired for the shapes of an `@`-path.
//!
//! Each message names the key by its path, with each segment as the program wrote it. The keys are
//! a path below an opened component, one of a group, a path with a parameter, one with a type by
//! its path and one with a lifetime, and one that a macro of the program writes. Of the group, the
//! message names the first key. The key `@app.Hexagon` has a mistake of its own, which gets its own
//! report.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E043 CGP-E044

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

pub struct Square;

pub struct Circle;

pub struct Scaled<Shape>(pub Shape);

pub struct App;

delegate_components! {
    App {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Square: SquareArea,
        @AreaCalculatorComponent.{ Circle, u32 }: OtherArea,
        @AreaCalculatorComponent.<Shape> Scaled<Shape>: ScaledArea,
        @app.std::string::String: TextArea,
        <'a> @app.names.&'a str: NameArea,
        @app.Hexagon: HexagonArea,
    }
}

pub struct ByMacro;

macro_rules! wire_path {
    ($context:ident, $shape:ident, $provider:ident) => {
        delegate_components! { $context { @app.$shape.greeter: $provider } }
    };
}

wire_path!(ByMacro, Square, MacroArea);

fn main() {}
