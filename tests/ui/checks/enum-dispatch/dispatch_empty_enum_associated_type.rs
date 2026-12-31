//! An enum without variants wired to `UseDispatch` for a component with an associated type.
//!
//! `UseDispatch` takes each associated type from the first variant's provider, and an enum without
//! variants has none. The tool's tree ends at `` `Sum![]: __Summarizer__type__Summary<App, UseContext>` ``,
//! the hidden helper's bound on the empty variant list, without a `[CGP-E001]` headline.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E101 CGP-E102 CGP-E103 CGP-E117

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Summarizer)]
#[derive_dispatch]
pub trait CanSummarize<T> {
    type Summary;

    fn summarize(&self, #[dispatch] value: &T) -> Self::Summary;
}

#[derive(CgpData)]
pub enum Never {}

pub struct App;

delegate_components! {
    App {
        open SummarizerComponent;

        @SummarizerComponent.Never: UseDispatch,
    }
}

check_components! {
    App {
        SummarizerComponent: Never,
    }
}

fn main() {}
