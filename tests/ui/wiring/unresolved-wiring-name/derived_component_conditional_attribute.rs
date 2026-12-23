//! A provider header whose derived component lacks its key's parameter, under a conditional
//! provider attribute.
//!
//! `AreaCalculatorComponent` takes the parameter `Shape`, and the provider macro derives the
//! component without it, so rustc reports missing generics on the trait's name. The macro stands
//! inside `cfg_attr`, where the tool does not find it to edit, so `[CGP-E070]` carries the
//! attribute to write as a plain help, without a fix. The caret keeps no label, since rustc's own
//! counts the arguments of a key that the program never wrote.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E070

use cgp::prelude::*;

#[cgp_component {
    name: AreaCalculatorComponent<Shape>,
    provider: AreaCalculator,
}]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

pub struct Square(pub f64);

pub struct SquareArea;

#[cfg_attr(not(test), cgp_provider)]
impl<Context> AreaCalculator<Context, Square> for SquareArea {
    fn area(_context: &Context, shape: &Square) -> f64 {
        shape.0 * shape.0
    }
}

fn main() {}
