//! Two components whose providers read one field of the wrong type, each checked on its own.
//!
//! `height` holds an `i32`, and both the area and the volume read it as an `f64`. Each check fails
//! with an `E0271`, whose `[CGP-E004]` headline states the mismatch itself. Such a failure is never
//! merged with another that shares its cause, unlike one whose headline gives way to the cause, so
//! each check keeps a block of its own.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E004 CGP-E101 CGP-E102 CGP-E112

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_component(VolumeCalculator)]
pub trait CanCalculateVolume {
    fn volume(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[cgp_impl(new BoxVolume)]
impl VolumeCalculator {
    fn volume(&self, #[implicit] depth: f64, #[implicit] height: f64) -> f64 {
        depth * height
    }
}

#[derive(HasField)]
pub struct Parcel {
    pub width: f64,
    pub depth: f64,
    pub height: i32,
}

delegate_components! {
    Parcel {
        AreaCalculatorComponent: RectangleArea,
        VolumeCalculatorComponent: BoxVolume,
    }
}

check_components! {
    Parcel {
        AreaCalculatorComponent,
        VolumeCalculatorComponent,
    }
}

fn main() {}
