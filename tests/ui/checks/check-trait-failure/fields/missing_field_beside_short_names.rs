//! A missing field whose name is one letter long, on a struct with other fields of one letter.
//!
//! `Point` has `x` and `y`, and `LenFromZ` reads `z`. Any two names of one letter are one edit
//! apart, so neither field is a likely slip of `z`, and only the missing field is to be reported.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_component(LenCalculator)]
pub trait CanCalculateLen {
    fn len(&self) -> f64;
}

#[cgp_impl(new LenFromZ)]
impl LenCalculator {
    fn len(&self, #[implicit] z: f64) -> f64 {
        z
    }
}

#[derive(HasField)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

delegate_components! {
    Point {
        LenCalculatorComponent: LenFromZ,
    }
}

check_components! {
    Point {
        LenCalculatorComponent,
    }
}

fn main() {}
