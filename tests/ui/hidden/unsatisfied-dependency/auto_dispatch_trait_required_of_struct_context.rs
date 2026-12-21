//! A provider that requires a `#[cgp_auto_dispatch]` trait of a struct context.
//!
//! `ReportArea` uses `HasArea`, and the struct `App` does not implement it. The trait's only impl
//! is its blanket impl for enums, which `App` can never use. The tool ends the chain at
//! ``[CGP-E117] the trait bound `App: HasArea` is not satisfied``, below the check's consumer and
//! the provider, and does not blame `App`'s missing `HasFields` or `HasExtractorRef`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E117

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

#[cgp_component(AreaReporter)]
pub trait CanReportArea {
    fn report_area(&self) -> String;
}

#[cgp_impl(new ReportArea)]
#[uses(HasArea)]
impl AreaReporter {
    fn report_area(&self) -> String {
        format!("{}", self.area())
    }
}

pub struct App;

delegate_components! {
    App {
        AreaReporterComponent: ReportArea,
    }
}

check_components! {
    App {
        AreaReporterComponent,
    }
}

fn main() {}
