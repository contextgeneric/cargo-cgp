//! Bodies that pass an undeclared trait's function as a value instead of calling it.
//!
//! `LoadNumber` passes `Self::raise_error` to `map_err` without declaring `CanRaiseError`, and
//! `SumArea` passes `Inner::area` to `map` without importing its inner provider. Each error names
//! the missing declaration, as for a call. The function gets no arguments in the body, so the help
//! on `CanRaiseError` leaves its source type for the reader. The bodies compile with
//! `#[uses(CanRaiseError<ParseIntError>)]` and `#[use_provider(Inner: AreaCalculator)]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030 CGP-E031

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
