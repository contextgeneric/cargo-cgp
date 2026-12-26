//! A component whose key takes a lifetime, needed over every lifetime and not wired.
//!
//! `ReportText` needs `for<'a> CanRead<'a>`, and `App` lacks an entry for `ReaderComponent<'a>`.
//! The tool fails with an internal error, and prints rustc's error with a note that says so.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component {
    name: ReaderComponent<'a>,
    provider: Reader,
}]
pub trait CanRead<'a> {
    fn read(&self, text: &'a str) -> usize;
}

#[cgp_component(Reporter)]
pub trait CanReport {
    fn report(&self) -> usize;
}

#[cgp_impl(new ReportText)]
impl<Context> Reporter for Context
where
    Context: for<'a> CanRead<'a>,
{
    fn report(&self) -> usize {
        self.read("text")
    }
}

pub struct App;

delegate_components! {
    App {
        ReporterComponent: ReportText,
    }
}

check_components! {
    App {
        ReporterComponent,
    }
}

fn main() {}
