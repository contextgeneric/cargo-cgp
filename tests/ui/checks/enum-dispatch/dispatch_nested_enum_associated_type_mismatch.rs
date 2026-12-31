//! An enum wired to `UseDispatch` with a payload that is wired to `UseDispatch` too, and gives the
//! associated type another type.
//!
//! The dispatch of `Shape` takes `Summary` from `Dot`, whose provider gives `u32`. The payload
//! `Group` takes it from its own first variant, whose provider `SummarizeLine` gives `u64`. The
//! tool names the mismatch on `UseDispatch`, which the context wires for `Group`. Nothing names
//! `SummarizeLine`, whose type has to change, and no `help` asks to change `UseDispatch`.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E103 CGP-E105 CGP-E116

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Summarizer)]
#[derive_dispatch]
pub trait CanSummarize<T> {
    type Summary;

    fn summarize(&self, #[dispatch] value: &T) -> Self::Summary;
}

pub struct Dot;
pub struct Line;

#[cgp_impl(new SummarizeDot)]
impl Summarizer<Dot> {
    type Summary = u32;

    fn summarize(&self, _value: &Dot) -> u32 {
        1
    }
}

#[cgp_impl(new SummarizeLine)]
impl Summarizer<Line> {
    type Summary = u64;

    fn summarize(&self, _value: &Line) -> u64 {
        1
    }
}

#[derive(CgpData)]
pub enum Group {
    Line(Line),
}

#[derive(CgpData)]
pub enum Shape {
    Dot(Dot),
    Group(Group),
}

pub struct App;

delegate_components! {
    App {
        open SummarizerComponent;

        @SummarizerComponent.Dot: SummarizeDot,
        @SummarizerComponent.Line: SummarizeLine,
        @SummarizerComponent.[Group, Shape]: UseDispatch,
    }
}

check_components! {
    App {
        SummarizerComponent: Shape,
    }
}

fn main() {}
