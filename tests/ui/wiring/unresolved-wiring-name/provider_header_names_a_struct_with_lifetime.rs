//! Provider headers whose derived component name is another struct, which takes a lifetime.
//!
//! The keys are `TextKey<'a>` and `AreaKey<Shape>`, and the program declares structs of the two
//! derived names. rustc reports the missing lifetime of such a struct as an `E0726` on the trait's
//! name, and the missing `IsProviderFor` impl for the real key as an `E0277`. Both follow from the
//! derived name, so each header gives one `[CGP-E070]`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E070

use cgp::prelude::*;

#[cgp_component {
    name: TextKey<'a>,
    provider: Reader,
}]
pub trait CanRead<'a> {
    fn read(&self, source: &'a str) -> &'a str;
}

pub struct ReaderComponent<'b>(pub &'b str);

#[cgp_component {
    name: AreaKey<Shape>,
    provider: AreaCalculator,
}]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

pub struct AreaCalculatorComponent<'b, Unit>(pub &'b Unit);

pub struct Square {
    pub side: f64,
}

#[cgp_impl(new ReadText)]
impl<'a> Reader<'a> {
    fn read(&self, source: &'a str) -> &'a str {
        source
    }
}

#[cgp_impl(new SquareArea)]
impl AreaCalculator<Square> {
    fn area(&self, shape: &Square) -> f64 {
        shape.side * shape.side
    }
}

fn main() {}
