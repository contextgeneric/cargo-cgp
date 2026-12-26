//! Two abstract-type traits of one name, of which one gives another type than a provider needs.
//!
//! `ReportBoth` needs `metric::HasUnitType` to give an `f64`, which it does, and
//! `imperial::HasUnitType` to give a `u32`, where `App` wires a `u8`. The message names the trait
//! with its module. The `help` names its key without one, so it does not say which entry to change.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E116

use cgp::prelude::*;

pub mod metric {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasUnitType {
        type Unit;
    }
}

pub mod imperial {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasUnitType {
        type Unit;
    }
}

#[cgp_component(Reporter)]
pub trait CanReport {
    fn report(&self);
}

#[cgp_impl(new ReportBoth)]
#[uses(metric::HasUnitType<Unit = f64>, imperial::HasUnitType<Unit = u32>)]
impl Reporter {
    fn report(&self) {}
}

pub struct App;

delegate_components! {
    App {
        ReporterComponent: ReportBoth,
        metric::UnitTypeProviderComponent: UseType<f64>,
        imperial::UnitTypeProviderComponent: UseType<u8>,
    }
}

check_components! {
    App {
        ReporterComponent,
    }
}

fn main() {}
