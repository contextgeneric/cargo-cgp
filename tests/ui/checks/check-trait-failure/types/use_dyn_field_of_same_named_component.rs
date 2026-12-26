//! A `UseDyn` field that holds the dyn trait of another component of the same name.
//!
//! `App` wires `metric::MeasurerComponent` to its field `measurer`, which holds a
//! `dyn imperial::DynMeasurer<App>`. The cause tells the two dyn traits apart. The `help` says that
//! the attribute is on `CanMeasure`, without saying on which of the two.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E117

use std::sync::Arc;

use cgp::core::component::UseDyn;
use cgp::prelude::*;

pub mod metric {
    use cgp::prelude::*;

    #[cgp_component(Measurer)]
    #[derive_dyn]
    pub trait CanMeasure {
        fn measure(&self) -> f64;
    }
}

pub mod imperial {
    use cgp::prelude::*;

    #[cgp_component(Measurer)]
    #[derive_dyn]
    pub trait CanMeasure {
        fn measure(&self) -> u32;
    }
}

#[derive(HasField)]
pub struct App {
    pub measurer: Arc<dyn imperial::DynMeasurer<App>>,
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
