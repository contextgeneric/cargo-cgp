//! Two checked components of one name, from two modules, which share one of their causes.
//!
//! Both providers need `Plain`, which `App` lacks, and each reads a field of its own that `App`
//! lacks. The headline names `CanMeasure` alone, and the chain draws both providers below one step
//! for it.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E110 CGP-E117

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

pub trait Plain {}

pub mod providers {
    use cgp::prelude::*;

    #[cgp_impl(new MeasureHeight)]
    #[uses(crate::Plain)]
    impl crate::metric::Measurer {
        fn measure(&self, #[implicit] height: f64) -> f64 {
            height
        }
    }

    #[cgp_impl(new MeasureFeet)]
    #[uses(crate::Plain)]
    impl crate::imperial::Measurer {
        fn measure(&self, #[implicit] feet: u32) -> u32 {
            feet
        }
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        metric::MeasurerComponent: providers::MeasureHeight,
        imperial::MeasurerComponent: providers::MeasureFeet,
    }
}

check_components! {
    App {
        metric::MeasurerComponent,
        imperial::MeasurerComponent,
    }
}

fn main() {}
