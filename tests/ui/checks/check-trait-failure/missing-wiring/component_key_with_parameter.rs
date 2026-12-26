//! A component whose key takes the parameter of its trait, needed for two types and not wired.
//!
//! The context needs an entry for `ShowerComponent<u8>` and one for `ShowerComponent<u16>`. The
//! message names one `ShowerComponent`, and the `help` writes it without its argument, which no
//! entry can do.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E113

use cgp::prelude::*;

#[cgp_component {
    name: ShowerComponent<T>,
    provider: Shower,
}]
pub trait CanShow<T> {
    fn show(&self, value: T) -> String;
}

#[cgp_component(Reporter)]
pub trait CanReport {
    fn report(&self) -> String;
}

#[cgp_impl(new ReportNumbers)]
#[uses(CanShow<u8>, CanShow<u16>)]
impl Reporter {
    fn report(&self) -> String {
        format!("{} {}", self.show(1u8), self.show(2u16))
    }
}

pub struct App;

delegate_components! {
    App {
        ReporterComponent: ReportNumbers,
    }
}

check_components! {
    App {
        ReporterComponent,
    }
}

fn main() {}
