//! Bodies that pass an undeclared trait's function as a value instead of calling it.
//!
//! `LoadNumber` passes `Self::raise_error` to `map_err` without declaring `CanRaiseError`, and
//! `SumArea` passes `Inner::area` to `map` without importing its inner provider. The tool reads the
//! calls of a body alone, so it finds no call at either caret and leaves rustc's `E0599`, whose
//! suggestions name the generated `__Context__` or bound the inner provider by the consumer trait.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Loader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoad {
    fn load(&self, text: &str) -> Result<u32, Error>;
}

#[cgp_impl(new LoadNumber)]
#[use_type(HasErrorType.Error)]
impl Loader {
    fn load(&self, text: &str) -> Result<u32, Error> {
        text.parse::<u32>().map_err(Self::raise_error)
    }
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new SumArea<Inner>)]
impl<Inner> AreaCalculator {
    fn area(&self) -> f64 {
        [self, self].into_iter().map(Inner::area).sum()
    }
}

fn main() {}
