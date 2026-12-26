//! More bodies that use an undeclared trait's function, or an inner provider's, as a value.
//!
//! `wave` binds `Self::greet` to a variable, and `CountGreets` does so in a closure. `SumShapes`
//! never says which `Shape` its inner provider is for. In `wave_twice`, one macro writes a value
//! and a call at one place. The tool reads calls alone, so only the last function gets a
//! `[CGP-E030]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E030

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u32;
}

#[cgp_component(Counter)]
pub trait CanCount {
    fn count(&self) -> u32;
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

#[cgp_fn]
pub fn wave(&self) -> u32 {
    let greet = Self::greet;
    greet(self)
}

#[cgp_impl(new CountGreets)]
impl Counter {
    fn count(&self) -> u32 {
        let run = || Some(self).map(Self::greet);
        run().unwrap_or(0)
    }
}

#[cgp_impl(new SumShapes<Inner>)]
impl<Shape, Inner> AreaCalculator<Vec<Shape>> {
    fn area(&self, shapes: &Vec<Shape>) -> f64 {
        let area = Inner::area;
        shapes.iter().map(|shape| area(self, shape)).sum()
    }
}

macro_rules! greet_by_value_and_call {
    ($context:expr, $name:ident) => {{
        let greet = Self::$name;
        greet($context) + $context.$name()
    }};
}

#[cgp_fn]
pub fn wave_twice(&self) -> u32 {
    greet_by_value_and_call!(self, greet)
}

fn main() {}
