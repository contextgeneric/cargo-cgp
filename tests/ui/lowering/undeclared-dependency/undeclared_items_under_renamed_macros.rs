//! Definitions written with `cgp_fn` and `cgp_impl` under other names, with an undeclared item of
//! each kind.
//!
//! The tool knows the macro behind a call by the name that the program writes. So it leaves rustc's
//! `E0599`s on `get_count` and `Inner::area`, although `#[uses]` and `#[use_provider]` are the
//! fixes. It knows the impl of the other two mistakes by its `__Context__`, and reports them as
//! `[CGP-E035]` and `[CGP-E036]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E035 CGP-E036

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
