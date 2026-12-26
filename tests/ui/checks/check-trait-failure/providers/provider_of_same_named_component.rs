//! A provider wired to a component that shares its name with the one that it provides.
//!
//! `MeasureFeet` provides `imperial::Measurer`, and `App` wires it under
//! `metric::MeasurerComponent`. The message says that `MeasureFeet` is not a provider of
//! `Measurer`, and its `help` that it provides `Measurer`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E115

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
        metric::MeasurerComponent: MeasureFeet,
    }
}

check_components! {
    App {
        metric::MeasurerComponent,
    }
}

fn main() {}
