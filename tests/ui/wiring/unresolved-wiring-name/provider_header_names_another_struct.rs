//! A provider header whose derived component name is another struct of the program.
//!
//! The component's key is `AreaKey<Shape>`, and the header `impl AreaCalculator<Square>` derives
//! the name `AreaCalculatorComponent`. The program declares a struct of that name, which takes a
//! parameter and is no component. rustc reports the missing parameter as an `E0107`, and the
//! missing `IsProviderFor` impl for `AreaKey<Square>` as an `E0277`. Both follow from the derived
//! name, so the tool gives one `[CGP-E070]`, whose `help` names the key in the attribute.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E070

use cgp::prelude::*;

#[cgp_component {
    name: AreaKey<Shape>,
    provider: AreaCalculator,
}]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

pub struct AreaCalculatorComponent<Unit>(pub PhantomData<Unit>);

pub struct Square {
    pub side: f64,
}

#[cgp_impl(new SquareArea)]
impl AreaCalculator<Square> {
    fn area(&self, shape: &Square) -> f64 {
        shape.side * shape.side
    }
}

fn main() {}
