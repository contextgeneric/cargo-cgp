//! Providers in the explicit-context form that call an inner provider, the context by its name, and
//! `Self::default()`.
//!
//! The tool reports the inner provider as `[CGP-E031]`, and the call of `Context::get_count` as
//! `[CGP-E030]`. It leaves `Self::default()`: `Default` is no CGP trait, and `Context` is the
//! provider's context and no inner provider.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030 CGP-E031

use cgp::prelude::*;

#[cgp_fn]
pub fn get_count(&self, #[implicit] count: &u64) -> u64 {
    *count
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u64;
}

#[cgp_impl(new ScaledExplicit<Inner>)]
impl<Context, Inner> AreaCalculator for Context {
    fn area(&self) -> f64 {
        Inner::area(self) * 2.0
    }
}

#[cgp_impl(new GreetExplicitDefault)]
impl<Context> Greeter for Context {
    fn greet(&self) -> u64 {
        let _ = Self::default();
        Context::get_count(self)
    }
}

fn main() {}
