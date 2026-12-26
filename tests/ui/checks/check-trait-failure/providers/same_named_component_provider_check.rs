//! A provider check of a component that shares its name with another one, with two causes.
//!
//! `MeasureHeight` provides `metric::Measurer`. It needs the field `height` and the trait `Plain`,
//! which `App` lacks. The headline and the chain name the provider trait `metric::Measurer`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E002 CGP-E102 CGP-E104 CGP-E110 CGP-E117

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

#[cgp_impl(new MeasureHeight)]
#[uses(Plain)]
impl metric::Measurer {
    fn measure(&self, #[implicit] height: f64) -> f64 {
        height
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

check_components! {
    #[check_providers(MeasureHeight)]
    App {
        metric::MeasurerComponent,
    }
}

fn main() {}
