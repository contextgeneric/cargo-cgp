//! A provider that needs two components of one name, from two modules, neither of which is wired.
//!
//! `ReportBoth` needs `metric::CanMeasure` and `imperial::CanMeasure`, and `App` wires neither
//! `MeasurerComponent`. The chain names each trait with its module. The message names the keys
//! without it, so it reads as if one entry were missing.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: hidden
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E113

use cgp::prelude::*;

pub mod metric {
    use cgp::prelude::*;

    #[cgp_component(Measurer)]
    pub trait CanMeasure {
        fn measure(&self) -> f64;
    }
}

pub mod imperial {
    use cgp::prelude::*;

    #[cgp_component(Measurer)]
    pub trait CanMeasure {
        fn measure(&self) -> u32;
    }
}

#[cgp_component(Reporter)]
pub trait CanReport {
    fn report(&self) -> String;
}

#[cgp_impl(new ReportBoth)]
#[uses(metric::CanMeasure, imperial::CanMeasure)]
impl Reporter {
    fn report(&self) -> String {
        format!(
            "{} m, or {} in",
            metric::CanMeasure::measure(self),
            imperial::CanMeasure::measure(self),
        )
    }
}

pub struct App;

delegate_components! {
    App {
        ReporterComponent: ReportBoth,
    }
}

check_components! {
    App {
        ReporterComponent,
    }
}

fn main() {}
