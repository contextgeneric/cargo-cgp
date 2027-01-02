//! A `#[cgp_impl]` header naming the consumer trait, over a body with a type error of its own.
//!
//! The tool reports the header as `[CGP-E032]` and drops the errors that follow from it. An `E0308`
//! in the impl counts as one only when it names the generated `__Context__`. The body's `"one"` in
//! place of an `f64` names no generated type, so rustc's error for it stays.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: acceptable
//@codes: CGP-E032

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new UnitArea)]
impl CanCalculateArea {
    fn area(&self) -> f64 {
        let side: f64 = "one";
        side * side
    }
}

fn main() {}
