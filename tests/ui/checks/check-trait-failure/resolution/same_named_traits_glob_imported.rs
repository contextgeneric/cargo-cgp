//! Two traits of one name, each of which a glob brings into a module of its own.
//!
//! `Measured` needs `metric::CanMeasure` and `imperial::CanMeasure`, and `App` implements neither.
//! A module that a glob imports from is left out only where the globs bring in one item of the
//! name, so the two bounds read apart.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E117

use cgp::prelude::*;

pub mod metric {
    pub trait CanMeasure {}
}

pub mod imperial {
    pub trait CanMeasure {}
}

pub mod heights {
    use crate::metric::*;

    pub fn in_meters<T: CanMeasure>(_value: &T) {}
}

pub mod lengths {
    use crate::imperial::*;

    pub fn in_feet<T: CanMeasure>(_value: &T) {}
}

#[cgp_component(Reporter)]
pub trait CanReport {
    fn report(&self);
}

#[cgp_impl(new Measured)]
#[uses(metric::CanMeasure, imperial::CanMeasure)]
impl Reporter {
    fn report(&self) {
        heights::in_meters(self);
        lengths::in_feet(self);
    }
}

pub struct App;

delegate_components! {
    App {
        ReporterComponent: Measured,
    }
}

check_components! {
    App {
        ReporterComponent,
    }
}

fn main() {}
