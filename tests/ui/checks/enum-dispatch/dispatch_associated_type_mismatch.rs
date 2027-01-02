//! An enum wired to `UseDispatch` whose variants' providers give different associated types.
//!
//! `UseDispatch` takes `Summary` from the first variant's provider, `String`, and requires every
//! other variant's provider to give the same type. `SummarizePen` gives `u32`. The tool's tree
//! descends through the walk's step for `Pen` to the mismatch. The mismatch names `SummarizePen`,
//! the provider `App` wires for `Pen`, in place of `UseDispatch`'s inner `UseContext`:
//! ``[CGP-E116] associated type `Summary` of `Summarizer` on `SummarizePen` is `u32`, but `String`
//! is required``. Its help says that dispatch takes `Summary` from the first variant, so
//! `SummarizePen` must give `String`.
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
