//! `UseDispatch` with an inner provider whose impls give the variants different associated types.
//!
//! `UseDispatch<SummarizeItems>` sends each variant's payload to `SummarizeItems` rather than to
//! the context's wiring. `SummarizeItems` gives `Summary` as `String` for `Book` and `u32` for
//! `Pen`, and dispatch requires every variant to give the first variant's type. The mismatch names
//! `SummarizeItems` itself, the provider that gives `u32`. Its help says that dispatch takes
//! `Summary` from the first variant, so `SummarizeItems` must give `String`.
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

pub struct SummarizeItems;

#[cgp_impl(SummarizeItems)]
impl Summarizer<Book> {
    type Summary = String;

    fn summarize(&self, value: &Book) -> String {
        format!("book of {} pages", value.0)
    }
}

#[cgp_impl(SummarizeItems)]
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

        @SummarizerComponent.Item: UseDispatch<SummarizeItems>,
    }
}

check_components! {
    App {
        SummarizerComponent: Item,
    }
}

fn main() {}
