//! A provider header under a conditional attribute, below another impl that has a provider
//! attribute.
//!
//! The tool looks for the attribute to edit in the source above the impl. `SquareArea`'s own stands
//! inside `cfg_attr`, where the search does not find it. The attribute of `GreetRaw` belongs to an
//! earlier impl, so the search passes it over. The `help` of `[CGP-E070]` therefore writes the
//! attribute out, and edits nothing.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E070

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component {
    name: AreaCalculatorComponent<Shape>,
    provider: AreaCalculator,
}]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

pub struct GreetRaw;

#[cgp_provider]
impl<Context> Greeter<Context> for GreetRaw {
    fn greet(_context: &Context) {}
}

pub struct Square;

pub struct SquareArea;

#[cfg_attr(not(test), cgp_provider)]
impl<Context> AreaCalculator<Context, Square> for SquareArea {
    fn area(_context: &Context, _shape: &Square) -> f64 {
        1.0
    }
}

fn main() {}
