//! A provider header under a conditional attribute, below another impl that has a provider
//! attribute.
//!
//! The tool looks for the attribute to edit in the source above the impl. `SquareArea`'s own stands
//! inside `cfg_attr`, where the search does not find it, so it takes the attribute of `GreetRaw`,
//! an earlier impl. The fix of `[CGP-E070]` therefore names the key of `AreaCalculator` on the
//! provider of `Greeter`, which is the wrong place.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
