//! A context that wires another component of the name that it needs.
//!
//! `App` wires `imperial::MeasurerComponent`, and the check needs `metric::MeasurerComponent`. The
//! message says that `App` lacks wiring for `MeasurerComponent`, which reads as the entry that it
//! has.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E113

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

#[cgp_impl(new MeasureFeet)]
impl imperial::Measurer {
    fn measure(&self) -> u32 {
        6
    }
}

pub struct App;

delegate_components! {
    App {
        imperial::MeasurerComponent: MeasureFeet,
    }
}

check_components! {
    App {
        metric::MeasurerComponent,
    }
}

fn main() {}
