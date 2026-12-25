//! Undeclared calls in a component's default method and in a generic function, which sit in no
//! trait impl.
//!
//! `CanGreet`'s default `greet` calls `get_count`, which `CanGreet` does not extend.
//! `#[cgp_component]` copies the method into the provider trait, so rustc reports an `E0599` for
//! `Self` and one for the generated `__Context__`. `scaled` calls `area` on a type parameter
//! without a bound. Neither place takes `#[uses]` or `#[use_provider]`, and the tool leaves all
//! three errors.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
    fn greet(&self) -> u64 {
        self.get_count()
    }
}

pub fn scaled<Inner>(scale: f64) -> f64 {
    Inner::area(&scale) * scale
}

fn main() {}
