//! Functions of a `#[cgp_module]` that call undeclared traits.
//!
//! The tool reports `[CGP-E030]` in a public function, in a private one, whose impl is another one,
//! and for a parameter of type `&Self`, which it reads as the context. `tripled` calls the private
//! function, which needs no declaration.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030

use cgp::prelude::*;

#[cgp_fn]
pub fn get_count(&self, #[implicit] count: &u64) -> u64 {
    *count
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_module]
pub mod counts {
    use super::{CanCalculateArea, GetCount};

    pub fn doubled(&self) -> u64 {
        self.get_count() * 2
    }

    pub fn tripled(&self) -> u64 {
        self.scaled(3)
    }

    fn scaled(&self, scale: u64) -> u64 {
        self.get_count() * scale
    }

    pub fn of_context(context: &Self) -> f64 {
        context.area()
    }
}

fn main() {}
