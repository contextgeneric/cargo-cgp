//! A component without `#[derive_dyn]` that is wired to `UseDyn`, beside another one of its name.
//!
//! `App` wires `metric::MeasurerComponent`, whose trait is not dispatched at runtime. The `help`
//! asks for the attribute on `CanMeasure`, without saying on which of the two.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E115

use cgp::core::component::UseDyn;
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

#[derive(HasField)]
pub struct App {
    pub measurer: u8,
}

delegate_components! {
    App {
        metric::MeasurerComponent: UseDyn<Symbol!("measurer")>,
    }
}

check_components! {
    App {
        metric::MeasurerComponent,
    }
}

fn main() {}
