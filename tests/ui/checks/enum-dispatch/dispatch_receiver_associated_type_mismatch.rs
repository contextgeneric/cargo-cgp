//! An enum context wired to `UseDispatch` whose payloads' own impls give different associated
//! types.
//!
//! Under receiver dispatch, each payload implements `CanSummarize` itself, and `UseDispatch` takes
//! `Summary` from the first variant, `Book`'s `String`. `Pen`'s impl gives `u32`. The mismatch
//! names `Pen`'s impl of `CanSummarize`, which gives the type, in place of `UseDispatch`'s inner
//! `UseContext`. Its help says that dispatch takes `Summary` from the first variant, so `Pen`'s
//! impl must give `String`.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E105 CGP-E116

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Summarizer)]
#[derive_dispatch]
pub trait CanSummarize {
    type Summary;

    fn summarize(#[dispatch] &self) -> Self::Summary;
}

#[derive(CgpData)]
pub enum Item {
    Book(Book),
    Pen(Pen),
}

pub struct Book(pub u32);
pub struct Pen(pub u32);

impl CanSummarize for Book {
    type Summary = String;

    fn summarize(&self) -> String {
        format!("book of {} pages", self.0)
    }
}

impl CanSummarize for Pen {
    type Summary = u32;

    fn summarize(&self) -> u32 {
        self.0
    }
}

delegate_components! {
    Item {
        SummarizerComponent: UseDispatch,
    }
}

check_components! {
    Item {
        SummarizerComponent,
    }
}

fn main() {}
