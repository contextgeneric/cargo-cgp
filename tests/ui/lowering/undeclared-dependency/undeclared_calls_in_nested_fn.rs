//! Undeclared calls on the type parameters of functions that a provider's method declares inside
//! its body.
//!
//! The parameters belong to the nested functions, so no attribute of the provider can bound them,
//! and the tool leaves both errors as rustc wrote them. For `Inner::area`, rustc suggests the
//! consumer trait, where a provider trait with its context belongs.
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

#[cgp_impl(new DoubledArea)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        fn doubled<Inner>(value: f64) -> f64 {
            Inner::area(&value) * 2.0
        }

        fn counted<Value>(value: &Value) -> u64 {
            value.get_count()
        }

        let _ = counted(&1_u8);
        doubled::<u8>(1.0)
    }
}

fn main() {}
