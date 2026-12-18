//! An enum wired to `UseDispatch` whose variants' providers give different associated types.
//!
//! `UseDispatch` takes `Summary` from the first variant's provider, `String`, and requires every
//! other variant's provider to give the same type. `SummarizePen` gives `u32`. rustc's `E0271`
//! names `<UseContext as Summarizer<App, Pen>>::Summary == String`, but the tool's tree ends at the
//! walk's step for `Pen`, `` `Enum! { Pen(Pen) }: __Summarizer__method__summarize<…>` ``.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E104 CGP-E117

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

pub struct App;

delegate_components! {
    App {
        open SummarizerComponent;

        @SummarizerComponent.Book: SummarizeBook,
        @SummarizerComponent.Pen: SummarizePen,
        @SummarizerComponent.Item: UseDispatch,
    }
}

check_components! {
    App {
        SummarizerComponent: Item,
    }
}

fn main() {}
