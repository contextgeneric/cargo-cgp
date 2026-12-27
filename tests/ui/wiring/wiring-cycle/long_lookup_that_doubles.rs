//! A lookup over a list of seventy items, whose state doubles at every step.
//!
//! `WorkStep` takes one item off the list at every step, and holds the state beside it twice. After
//! some twenty steps the tool does not follow the type any further, and says that the lookup never
//! resolves because it grows at every step. It does end, in `WorkEnd`. rustc's own error asks for a
//! higher recursion limit, which is right.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: CGP-E021

use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;

#[cgp_component(Worker)]
pub trait CanWork<Job> {
    fn work(&self, job: Job);
}

pub struct State<Items, Done>(pub Items, pub Done);

pub trait HasItems {
    type Items;
}

pub struct Long;

impl HasItems for Long {
    type Items = Product![
        u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8,
        u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8,
        u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8,
        u8,
    ];
}

#[cgp_impl(new WorkLong)]
#[uses(CanWork<State<<Long as HasItems>::Items, ()>>)]
impl Worker<Long> {
    fn work(&self, _job: Long) {}
}

#[cgp_impl(new WorkStep)]
#[uses(CanWork<State<Rest, (Done, Done)>>)]
impl<Item, Rest, Done> Worker<State<Cons<Item, Rest>, Done>> {
    fn work(&self, _job: State<Cons<Item, Rest>, Done>) {}
}

#[cgp_impl(new WorkEnd)]
impl<Done> Worker<State<Nil, Done>> {
    fn work(&self, _job: State<Nil, Done>) {}
}

pub struct App;

delegate_components! {
    App {
        open WorkerComponent;

        @WorkerComponent.Long: WorkLong,
        @WorkerComponent.<Item, Rest, Done> State<Cons<Item, Rest>, Done>: WorkStep,
        @WorkerComponent.<Done> State<Nil, Done>: WorkEnd,
    }
}

check_components! {
    App {
        WorkerComponent: Long,
    }
}

fn main() {}
