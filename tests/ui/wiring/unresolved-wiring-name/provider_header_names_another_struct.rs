//! A provider header whose derived component name is another struct of the program.
//!
//! The component's key is `AreaKey<Shape>`, and the header `impl AreaCalculator<Square>` derives
//! the name `AreaCalculatorComponent`. The program declares a struct of that name, which takes a
//! parameter and is no component. rustc reports the missing parameter as an `E0107`. The tool
//! rewords such an error only when the struct is the component's key, so rustc's text stays.
//! rustc's second error names `AreaKey<Square>` inside an `IsProviderFor` bound. Nothing says that
//! the attribute should name that key, as `#[cgp_impl(new SquareArea: AreaKey<Square>)]`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
