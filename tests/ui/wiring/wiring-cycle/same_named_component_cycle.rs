//! A wiring cycle found by a check, in a component that shares its name with another one.
//!
//! `App` wires `metric::MeasurerComponent` to `UseContext`, which needs `metric::CanMeasure` again.
//! The message names the consumer trait and the provider trait without their module.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: usability
//@codes: CGP-E020

use cgp::core::component::UseContext;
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

pub struct App;

delegate_components! {
    App {
        metric::MeasurerComponent: UseContext,
    }
}

check_components! {
    App {
        metric::MeasurerComponent,
    }
}

fn main() {}
