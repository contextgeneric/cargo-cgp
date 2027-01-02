//! A variant's payload wired to an aggregate provider whose entry gives another associated type.
//!
//! `App` wires `Pen` to `PenSummarizers`, an aggregate that opens `SummarizerComponent` and wires
//! `Pen` to `SummarizePen`. `SummarizePen` gives `Summary` as `u32`, and dispatch requires the
//! first variant's `String`. The mismatch names `SummarizePen`, which gives the type, rather than
//! the aggregate it is reached through. Its help says that dispatch takes `Summary` from the first
//! variant, so `SummarizePen` must give `String`.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E103 CGP-E105 CGP-E116

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Summarizer)]
#[derive_dispatch]
pub trait CanSummarize<T> {
    type Summary;

    fn summarize(&self, #[dispatch] value: &T) -> Self::Summary;
}

#[derive(CgpData)]
pub enum Item {
    Book(Book),
    Pen(Pen),
}

pub struct Book(pub u32);
pub struct Pen(pub u32);

#[cgp_impl(new SummarizeBook)]
impl Summarizer<Book> {
    type Summary = String;

    fn summarize(&self, value: &Book) -> String {
        format!("book of {} pages", value.0)
    }
}

#[cgp_impl(new SummarizePen)]
impl Summarizer<Pen> {
    type Summary = u32;

    fn summarize(&self, value: &Pen) -> u32 {
        value.0
    }
}

delegate_components! {
    new PenSummarizers {
        open SummarizerComponent;

        @SummarizerComponent.Pen: SummarizePen,
    }
}

pub struct App;

delegate_components! {
    App {
        open SummarizerComponent;

        @SummarizerComponent.Book: SummarizeBook,
        @SummarizerComponent.Pen: PenSummarizers,
        @SummarizerComponent.Item: UseDispatch,
    }
}

check_components! {
    App {
        SummarizerComponent: Item,
    }
}

fn main() {}
