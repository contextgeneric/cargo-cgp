//! Definitions written with `cgp_fn` and `cgp_impl` under other names, with an undeclared item of
//! each kind.
//!
//! The tool knows the macro behind an impl by its definition, whatever name the program imports it
//! by. So the undeclared trait, the inner provider, the abstract type, and the component's
//! requirement each get their code.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030 CGP-E031 CGP-E035 CGP-E036

use cgp::prelude::{cgp_fn as context_fn, cgp_impl as provider_impl, *};

#[cgp_fn]
pub fn get_count(&self, #[implicit] count: &u64) -> u64 {
    *count
}

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_component(AreaCalculator)]
#[extend(HasName)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[context_fn]
pub fn doubled_count(&self) -> u64 {
    self.get_count() * 2
}

#[provider_impl(new ScaledArea<Inner>)]
impl<Inner> AreaCalculator {
    fn area(&self) -> f64 {
        let _error: Option<Self::Error> = None;
        let _count = self.get_count();
        Inner::area(self) * 2.0
    }
}

fn main() {}
